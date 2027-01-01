use core::convert::Infallible;
use core::fmt;
use core::ptr::NonNull;
use core::sync::atomic::{AtomicBool, Ordering};
use spin::Mutex;

use embedded_graphics::draw_target::DrawTarget;
use embedded_graphics::geometry::{OriginDimensions, Size};
use embedded_graphics::mono_font::MonoTextStyleBuilder;
use embedded_graphics::pixelcolor::Rgb888;
use embedded_graphics::prelude::*;
use embedded_graphics::text::{Baseline, Text};
use ibm437::{IBM437_8X8_BOLD, IBM437_8X8_REGULAR, IBM437_9X14_REGULAR};
use virtio_drivers::device::gpu::VirtIOGpu;
use virtio_drivers::device::input::{InputEvent, VirtIOInput};
use virtio_drivers::transport::DeviceType;
use virtio_drivers::transport::mmio::MmioTransport;

use crate::virtio::{self, KernelHal, Slot};
use crate::{paging, plic, timer};

const WIDTH_8X8: u32 = 640;
const HEIGHT_8X8: u32 = 400;
// 80 columns x 40 rows, matching the 8x8 layout's usable grid while using
// the larger 9x14 glyphs.
const WIDTH_9X14: u32 = 720;
const HEIGHT_9X14: u32 = 560;
// Larger modes use the same 80x40 grid with pixel-doubled glyphs.
const WIDTH_16X16: u32 = 1280;
const HEIGHT_16X16: u32 = 640;
const WIDTH_18X28: u32 = 1440;
const HEIGHT_18X28: u32 = 1120;

const DEFAULT_FG: Rgb888 = Rgb888::new(0xee, 0xee, 0xee);
const DEFAULT_BG: Rgb888 = Rgb888::new(0x14, 0x14, 0x18);

const EV_KEY: u16 = 0x01;
const KEY_RELEASE: u32 = 0;
const KEY_PRESS: u32 = 1;
const KEY_REPEAT: u32 = 2;
const KEY_LEFTSHIFT: u16 = 42;
const KEY_RIGHTSHIFT: u16 = 54;
const KEY_LEFTCTRL: u16 = 29;
const KEY_RIGHTCTRL: u16 = 97;

/// Larger displays are drawn at half size. This is a little more than 4K.
const MAX_DISPLAY_BYTES: usize = 38 * 1024 * 1024;
/// Memory that the framebuffer leaves for other drivers.
const SPARE_BYTES: usize = 256 * 1024;

// The guest keeps the console in a fixed logical pixel canvas for each font
// mode and scales that canvas uniformly into the physical display scanout.
const MAX_LOGICAL_BYTES: usize =
    (WIDTH_18X28 as usize) * (HEIGHT_18X28 as usize) * 4;

#[repr(align(4096))]
struct Align4096<T>(T);

static mut LOGICAL_FB: Align4096<[u8; MAX_LOGICAL_BYTES]> =
    Align4096([0; MAX_LOGICAL_BYTES]);

/// The keyboard's slot, once its interrupt is enabled.
static KEYBOARD: Mutex<Option<Slot>> = Mutex::new(None);
/// Set by the interrupt handler when the keyboard has queued events.
static KEYBOARD_EVENT: AtomicBool = AtomicBool::new(false);

/// Handle a device interrupt. The events are read later by `poll_input`.
pub fn handle_interrupt(irq: u32) {
    // The lock is only held elsewhere before the interrupt is enabled.
    if let Some(slot) = KEYBOARD.lock().filter(|slot| slot.irq == irq) {
        virtio::acknowledge_interrupt(slot);
        KEYBOARD_EVENT.store(true, Ordering::Release);
    }
}

#[derive(Debug)]
pub enum GraphicsInitError {
    MissingGpu,
    MissingKeyboard,
    Driver,
}

impl fmt::Display for GraphicsInitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GraphicsInitError::MissingGpu => write!(f, "virtio-gpu device not found"),
            GraphicsInitError::MissingKeyboard => write!(f, "virtio-keyboard device not found"),
            GraphicsInitError::Driver => write!(f, "failed to initialize virtio driver"),
        }
    }
}

type Gpu = VirtIOGpu<KernelHal, MmioTransport<'static>>;
type Input = VirtIOInput<KernelHal, MmioTransport<'static>>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum KeymapMode {
    No,
    En,
}

pub struct FramebufferConsole {
    gpu: Gpu,
    input: Input,
    fb_ptr: NonNull<u8>,
    fb_len: usize,
    display_width: u32,
    display_height: u32,
    width: u32,
    height: u32,
    logical_len: usize,
    ansi_state: AnsiState,
    cursor_x: usize,
    cursor_y: usize,
    default_foreground: Rgb888,
    default_background: Rgb888,
    foreground: Rgb888,
    background: Rgb888,
    font_mode: FontMode,
    keybuf: [u8; 64],
    key_head: usize,
    key_tail: usize,
    shift_down: bool,
    ctrl_down: bool,
    /// Text rows that differ from the display, one bit each.
    dirty_rows: u64,
    /// The area around the text has to be filled as well.
    border_dirty: bool,
    keymap: KeymapMode,
    keyboard_interrupt: bool,
}

impl FramebufferConsole {
    pub fn new() -> Result<Self, GraphicsInitError> {
        let (gpu_transport, _) =
            virtio::find_device(DeviceType::GPU).ok_or(GraphicsInitError::MissingGpu)?;
        let (input_transport, input_slot) =
            virtio::find_device(DeviceType::Input).ok_or(GraphicsInitError::MissingKeyboard)?;

        let mut gpu = VirtIOGpu::<KernelHal, _>::new(gpu_transport)
            .map_err(|_| GraphicsInitError::Driver)?;
        let input = VirtIOInput::<KernelHal, _>::new(input_transport)
            .map_err(|_| GraphicsInitError::Driver)?;

        let (width, height) = Self::resolution_for(FontMode::Regular8x8);
        let fallback = (WIDTH_8X8, HEIGHT_8X8);
        // Prefer whichever valid mode the device reports is larger: EDID
        // timings cannot describe some very large modes, and some hosts
        // return a small generic EDID mode while the current resolution
        // already matches the physical display.
        let preferred = gpu.edid_preferred_resolution().ok();
        let current = gpu.resolution().ok();
        let mut display_width = fallback.0;
        let mut display_height = fallback.1;
        let mut best_pixels = 0u64;
        for (w, h) in [preferred, current].into_iter().flatten() {
            if w < 320 || h < 200 || w > 8192 || h > 8192 {
                continue;
            }
            let pixels = w as u64 * h as u64;
            if pixels > best_pixels {
                best_pixels = pixels;
                display_width = w;
                display_height = h;
            }
        }
        // Halve modes that are too large, which keeps the aspect ratio and
        // lets the host scale by a whole number.
        let max_display_bytes =
            MAX_DISPLAY_BYTES.min(paging::free_bytes().saturating_sub(SPARE_BYTES));
        let max_display_pixels = (max_display_bytes / 4) as u64;
        while (display_width as u64) * (display_height as u64) > max_display_pixels {
            display_width /= 2;
            display_height /= 2;
        }
        if display_width < 320
            || display_height < 200
            || display_width > 8192
            || display_height > 8192
        {
            display_width = fallback.0;
            display_height = fallback.1;
        }
        let (display_width, display_height, fb) = loop {
            match gpu.change_resolution(display_width, display_height) {
                Ok(fb) => break (display_width, display_height, fb),
                Err(_) if (display_width, display_height) != fallback => {
                    display_width = fallback.0;
                    display_height = fallback.1;
                }
                Err(_) => return Err(GraphicsInitError::Driver),
            }
        };
        let fb_ptr = NonNull::new(fb.as_mut_ptr()).ok_or(GraphicsInitError::Driver)?;
        let fb_len = fb.len();
        let logical_len = (width as usize) * (height as usize) * 4;

        let mut console = Self {
            gpu,
            input,
            fb_ptr,
            fb_len,
            display_width,
            display_height,
            width,
            height,
            logical_len,
            ansi_state: AnsiState::Ground,
            cursor_x: 0,
            cursor_y: 0,
            default_foreground: DEFAULT_FG,
            default_background: DEFAULT_BG,
            foreground: DEFAULT_FG,
            background: DEFAULT_BG,
            font_mode: FontMode::Regular8x8,
            keybuf: [0; 64],
            key_head: 0,
            key_tail: 0,
            shift_down: false,
            ctrl_down: false,
            dirty_rows: 0,
            border_dirty: true,
            keymap: KeymapMode::No,
            keyboard_interrupt: false,
        };

        *KEYBOARD.lock() = Some(input_slot);
        console.keyboard_interrupt = plic::enable_irq(input_slot.irq);
        console.clear_screen();
        console.flush();

        Ok(console)
    }

    fn flush(&mut self) {
        self.present_logical_to_display();
        let _ = self.gpu.flush();
        self.dirty_rows = 0;
        self.border_dirty = false;
    }

    fn logical_framebuffer_mut(&mut self) -> &mut [u8] {
        unsafe {
            let ptr = core::ptr::addr_of_mut!(LOGICAL_FB) as *mut u8;
            core::slice::from_raw_parts_mut(ptr, self.logical_len)
        }
    }

    fn present_logical_to_display(&mut self) {
        let lw = self.width as usize;
        let lh = self.height as usize;
        let dw = self.display_width as usize;
        let dh = self.display_height as usize;
        if lw == 0 || lh == 0 || dw == 0 || dh == 0 || self.logical_len == 0 {
            return;
        }
        let logical_ptr = core::ptr::addr_of!(LOGICAL_FB) as *const u32;
        let display_ptr = self.fb_ptr.as_ptr() as *mut u32;
        let logical_len = self.logical_len / 4;
        let display_len = self.fb_len / 4;
        let bg = self.background;
        let bg_pixel = u32::from_ne_bytes([bg.b(), bg.g(), bg.r(), 0xff]);
        let logical = unsafe { core::slice::from_raw_parts(logical_ptr, logical_len) };
        let display = unsafe { core::slice::from_raw_parts_mut(display_ptr, display_len) };

        // Uniform scaling preserves the logical canvas aspect ratio inside
        // the emulated screen resolution (which in turn matches the host
        // physical display), so the host never has to stretch the guest.
        let scale_fp = core::cmp::min(
            ((dw as u64) << 16) / (lw as u64),
            ((dh as u64) << 16) / (lh as u64),
        )
        .max(1);
        let active_w = (((lw as u64) * scale_fp) >> 16) as usize;
        let active_h = (((lh as u64) * scale_fp) >> 16) as usize;
        if active_w == 0 || active_h == 0 {
            return;
        }
        let offset_x = (dw - active_w) / 2;
        let offset_y = (dh - active_h) / 2;

        if self.border_dirty {
            // Letterbox/pillarbox any unused area with the background.
            display.fill(bg_pixel);
        }

        let (_, cell_h) = self.cell_size();
        let cell_h = cell_h as usize;
        for row in 0..self.rows() {
            if self.dirty_rows & (1 << row) == 0 {
                continue;
            }
            // Display row `dy` shows canvas row `dy * lh / active_h`.
            let first_dy = (row * cell_h * active_h).div_ceil(lh);
            let end_dy = ((row + 1) * cell_h * active_h).div_ceil(lh);
            let mut last_src_y = usize::MAX;
            for dy in first_dy..end_dy {
                let src_y = dy * lh / active_h;
                let start = (offset_y + dy) * dw + offset_x;
                if src_y == last_src_y {
                    // Consecutive display rows often show the same canvas row
                    // when upscaling; copying the finished row is faster.
                    display.copy_within(start - dw..start - dw + active_w, start);
                    continue;
                }
                last_src_y = src_y;
                let source = &logical[src_y * lw..(src_y + 1) * lw];
                let mut src_x = 0usize;
                let mut x_acc = 0usize;
                for pixel in &mut display[start..start + active_w] {
                    *pixel = source[src_x];
                    x_acc += lw;
                    while x_acc >= active_w {
                        x_acc -= active_w;
                        src_x += 1;
                    }
                }
            }
        }
    }

    fn clear_screen(&mut self) {
        let bg = self.background;
        let fb = self.logical_framebuffer_mut();
        for pixel in fb.chunks_exact_mut(4) {
            pixel[0] = bg.b();
            pixel[1] = bg.g();
            pixel[2] = bg.r();
            pixel[3] = 0xff;
        }
        self.cursor_x = 0;
        self.cursor_y = 0;
        self.dirty_rows = u64::MAX;
    }

    fn scroll_up(&mut self) {
        let stride = (self.width as usize) * 4;
        let (_, cell_h) = self.cell_size();
        let row_bytes = stride * (cell_h as usize);
        let visible_bytes = stride * (self.height as usize);
        let bg = self.background;
        let fb = self.logical_framebuffer_mut();

        fb.copy_within(row_bytes..visible_bytes, 0);

        for pixel in fb[(visible_bytes - row_bytes)..visible_bytes].chunks_exact_mut(4) {
            pixel[0] = bg.b();
            pixel[1] = bg.g();
            pixel[2] = bg.r();
            pixel[3] = 0xff;
        }
        self.dirty_rows = u64::MAX;
    }

    fn newline(&mut self) {
        self.cursor_x = 0;
        self.cursor_y += 1;
        let rows = self.rows();
        if self.cursor_y >= rows {
            self.cursor_y = rows - 1;
            self.scroll_up();
        }
    }

    fn draw_char(&mut self, ch: char) {
        if self.cursor_x >= self.cols() {
            self.newline();
        }

        let (cell_w, cell_h) = self.cell_size();
        let px = (self.cursor_x as i32) * (cell_w as i32);
        let py = (self.cursor_y as i32) * (cell_h as i32);

        let style = MonoTextStyleBuilder::new()
            .font(self.current_font())
            .text_color(self.foreground)
            .background_color(self.background)
            .build();

        let glyph_scale = self.glyph_scale();
        let mut surface = FramebufferSurface {
            width: self.width,
            height: self.height,
            fb: self.logical_framebuffer_mut(),
            origin_x: px,
            origin_y: py,
            scale: glyph_scale,
        };

        let mut text = [0u8; 4];
        let s = ch.encode_utf8(&mut text);
        let _ = Text::with_baseline(s, Point::new(0, 0), style, Baseline::Top).draw(&mut surface);

        self.cursor_x += 1;
        self.dirty_rows |= 1 << self.cursor_y;
    }

    fn process_event(&mut self, event: InputEvent) {
        if event.event_type != EV_KEY {
            return;
        }

        if event.code == KEY_LEFTSHIFT || event.code == KEY_RIGHTSHIFT {
            self.shift_down = event.value != KEY_RELEASE;
            return;
        }
        if event.code == KEY_LEFTCTRL || event.code == KEY_RIGHTCTRL {
            self.ctrl_down = event.value != KEY_RELEASE;
            return;
        }
        if event.value != KEY_PRESS && event.value != KEY_REPEAT {
            return;
        }

        if let Some(byte) = map_keycode(event.code, self.shift_down, self.ctrl_down, self.keymap)
        {
            self.enqueue_key(byte);
        }
    }

    fn poll_input(&mut self) {
        // Clear this before looking: an event that arrives afterwards sets it
        // again, and `wait_until` then returns at once.
        KEYBOARD_EVENT.store(false, Ordering::Release);
        while let Some(event) = self.input.pop_pending_event() {
            self.process_event(event);
        }
    }

    fn enqueue_key(&mut self, key: u8) {
        let next = (self.key_tail + 1) % self.keybuf.len();
        if next == self.key_head {
            return;
        }
        self.keybuf[self.key_tail] = key;
        self.key_tail = next;
    }

    fn dequeue_key(&mut self) -> Option<u8> {
        if self.key_head == self.key_tail {
            return None;
        }
        let key = self.keybuf[self.key_head];
        self.key_head = (self.key_head + 1) % self.keybuf.len();
        Some(key)
    }

    fn csi_clear_screen(&mut self) {
        self.clear_screen();
    }

    fn csi_cursor_position(&mut self, row: usize, col: usize) {
        self.cursor_y = row.min(self.rows().saturating_sub(1));
        self.cursor_x = col.min(self.cols().saturating_sub(1));
    }

    fn cols(&self) -> usize {
        let (cell_w, _) = self.cell_size();
        (self.width / cell_w) as usize
    }

    fn rows(&self) -> usize {
        let (_, cell_h) = self.cell_size();
        (self.height / cell_h) as usize
    }

    fn resolution_for(mode: FontMode) -> (u32, u32) {
        match mode {
            FontMode::Regular9x14 => (WIDTH_9X14, HEIGHT_9X14),
            FontMode::Large8x8 => (WIDTH_16X16, HEIGHT_16X16),
            FontMode::Large9x14 => (WIDTH_18X28, HEIGHT_18X28),
            FontMode::Regular8x8 | FontMode::Bold8x8 => (WIDTH_8X8, HEIGHT_8X8),
        }
    }

    fn cell_size(&self) -> (u32, u32) {
        match self.font_mode {
            FontMode::Regular8x8 | FontMode::Bold8x8 => (8, 8),
            FontMode::Regular9x14 => (9, 14),
            FontMode::Large8x8 => (16, 16),
            FontMode::Large9x14 => (18, 28),
        }
    }

    fn glyph_scale(&self) -> u32 {
        match self.font_mode {
            FontMode::Large8x8 | FontMode::Large9x14 => 2,
            _ => 1,
        }
    }

    fn current_font(&self) -> &'static embedded_graphics::mono_font::MonoFont<'static> {
        match self.font_mode {
            FontMode::Regular8x8 | FontMode::Large8x8 => &IBM437_8X8_REGULAR,
            FontMode::Bold8x8 => &IBM437_8X8_BOLD,
            FontMode::Regular9x14 | FontMode::Large9x14 => &IBM437_9X14_REGULAR,
        }
    }

    fn set_font_mode(&mut self, mode: FontMode) {
        if self.font_mode == mode {
            return;
        }
        let (width, height) = Self::resolution_for(mode);
        self.width = width;
        self.height = height;
        self.logical_len = (width as usize) * (height as usize) * 4;
        self.font_mode = mode;
        self.border_dirty = true;
        self.clear_screen();
    }

    fn apply_sgr(&mut self, params: &[u16; 4], count: usize) {
        if count == 0 {
            self.foreground = self.default_foreground;
            self.background = self.default_background;
            return;
        }

        for index in 0..count.min(params.len()) {
            let code = params[index];
            match code {
                0 => {
                    self.foreground = self.default_foreground;
                    self.background = self.default_background;
                }
                30..=37 | 90..=97 => {
                    if let Some(color) = sgr_color(code) {
                        self.foreground = color;
                    }
                }
                39 => self.foreground = self.default_foreground,
                40..=47 | 100..=107 => {
                    if let Some(color) = sgr_color(code - 10) {
                        self.background = color;
                    }
                }
                49 => self.background = self.default_background,
                _ => {}
            }
        }
    }

    fn apply_font_command(&mut self, params: &[u16; 4], count: usize) {
        let index = get_param(params, count, 0, 0);
        let mode = match index {
            1 => FontMode::Bold8x8,
            2 => FontMode::Regular9x14,
            3 => FontMode::Large8x8,
            4 => FontMode::Large9x14,
            _ => FontMode::Regular8x8,
        };
        self.set_font_mode(mode);
    }
    fn apply_keymap_command(&mut self, params: &[u16; 4], count: usize) {
        let index = get_param(params, count, 0, 0);
        self.keymap = if index == 1 {
            KeymapMode::En
        } else {
            KeymapMode::No
        };
    }
}

impl game::io::Console for FramebufferConsole {
    fn write_byte(&mut self, byte: u8) {
        self.feed_ansi(byte);
    }

    fn poll_byte(&mut self) -> Option<u8> {
        self.poll_input();
        self.dequeue_key()
    }

    fn has_input(&mut self) -> bool {
        self.poll_input();
        self.key_head != self.key_tail
    }

    fn needs_polling(&self) -> bool {
        !self.keyboard_interrupt
    }

    fn now_ms(&mut self) -> u64 {
        timer::now_ms()
    }

    fn wait_until(&mut self, deadline_ms: Option<u64>) {
        if self.dirty_rows != 0 {
            self.flush();
        }
        timer::wait_for_interrupt(deadline_ms, || KEYBOARD_EVENT.load(Ordering::Acquire));
    }

    fn save_slot(&mut self, bytes: &[u8]) -> bool {
        crate::storage::store_save(bytes)
    }

    fn load_slot(&mut self) -> Option<alloc::vec::Vec<u8>> {
        crate::storage::load_save()
    }

    fn delete_slot(&mut self) -> bool {
        crate::storage::delete_save()
    }

    fn save_options(&mut self, bytes: &[u8]) -> bool {
        crate::storage::store_options(bytes)
    }

    fn load_options(&mut self) -> Option<alloc::vec::Vec<u8>> {
        crate::storage::load_options()
    }

    fn save_bones(&mut self, bytes: &[u8]) -> bool {
        crate::storage::store_bones(bytes)
    }

    fn load_bones(&mut self) -> Option<alloc::vec::Vec<u8>> {
        crate::storage::load_bones()
    }

    fn save_scores(&mut self, bytes: &[u8]) -> bool {
        crate::storage::store_scores(bytes)
    }

    fn load_scores(&mut self) -> Option<alloc::vec::Vec<u8>> {
        crate::storage::load_scores()
    }
}

#[derive(Clone, Copy)]
enum AnsiState {
    Ground,
    Esc,
    Csi {
        params: [u16; 4],
        count: usize,
        current: u16,
        has_current: bool,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FontMode {
    Regular8x8,
    Bold8x8,
    Regular9x14,
    Large8x8,
    Large9x14,
}

impl FramebufferConsole {
    fn feed_ansi(&mut self, byte: u8) {
        match self.ansi_state {
            AnsiState::Ground => match byte {
                0x1b => self.ansi_state = AnsiState::Esc,
                b'\n' => self.newline(),
                b'\r' => self.cursor_x = 0,
                b'\t' => {
                    let next = (self.cursor_x + 8) & !7;
                    self.cursor_x = next.min(self.cols().saturating_sub(1));
                }
                0x08 => self.cursor_x = self.cursor_x.saturating_sub(1),
                _ if byte >= 0x20 => self.draw_char(crate::console::cp437_char(byte)),
                _ => {}
            },
            AnsiState::Esc => {
                if byte == b'[' {
                    self.ansi_state = AnsiState::Csi {
                        params: [0; 4],
                        count: 0,
                        current: 0,
                        has_current: false,
                    };
                } else {
                    self.ansi_state = AnsiState::Ground;
                }
            }
            AnsiState::Csi {
                mut params,
                mut count,
                mut current,
                mut has_current,
            } => {
                match byte {
                    b'0'..=b'9' => {
                        current = current.saturating_mul(10).saturating_add((byte - b'0') as u16);
                        has_current = true;
                    }
                    b';' => {
                        if count < params.len() {
                            params[count] = if has_current { current } else { 0 };
                            count += 1;
                        }
                        current = 0;
                        has_current = false;
                    }
                    action => {
                        if count < params.len() {
                            params[count] = if has_current { current } else { 0 };
                            count += 1;
                        }
                        self.handle_csi(action, &params, count);
                        self.ansi_state = AnsiState::Ground;
                        return;
                    }
                }

                self.ansi_state = AnsiState::Csi {
                    params,
                    count,
                    current,
                    has_current,
                };
            }
        }
    }

    fn handle_csi(&mut self, action: u8, params: &[u16; 4], count: usize) {
        match action {
            b'J' => {
                let mode = get_param(params, count, 0, 0);
                if mode == 2 {
                    self.csi_clear_screen();
                }
            }
            b'H' | b'f' => {
                let row = get_param(params, count, 0, 1).saturating_sub(1) as usize;
                let col = get_param(params, count, 1, 1).saturating_sub(1) as usize;
                self.csi_cursor_position(row, col);
            }
            b'm' => self.apply_sgr(params, count),
            b'z' => self.apply_font_command(params, count),
            b'k' => self.apply_keymap_command(params, count),
            _ => {}
        }
    }
}


fn sgr_color(code: u16) -> Option<Rgb888> {
    let color = match code {
        30 => Rgb888::new(0x00, 0x00, 0x00),
        31 => Rgb888::new(0xcc, 0x44, 0x44),
        32 => Rgb888::new(0x55, 0xbb, 0x55),
        33 => Rgb888::new(0xcc, 0x99, 0x55), // light brown
        34 => Rgb888::new(0x55, 0x88, 0xdd),
        35 => Rgb888::new(0xbb, 0x66, 0xcc),
        36 => Rgb888::new(0x44, 0xbb, 0xbb),
        37 => Rgb888::new(0xdd, 0xdd, 0xdd),
        90 => Rgb888::new(0x66, 0x66, 0x66),
        91 => Rgb888::new(0xff, 0x66, 0x66),
        92 => Rgb888::new(0x66, 0xff, 0x66),
        93 => Rgb888::new(0xff, 0xff, 0x66),
        94 => Rgb888::new(0x66, 0x99, 0xff),
        95 => Rgb888::new(0xdd, 0x88, 0xff),
        96 => Rgb888::new(0x66, 0xff, 0xff),
        97 => Rgb888::new(0xff, 0xff, 0xff),
        _ => return None,
    };
    Some(color)
}

fn get_param(params: &[u16; 4], count: usize, index: usize, default: u16) -> u16 {
    if index >= count {
        return default;
    }
    let value = params[index];
    if value == 0 {
        default
    } else {
        value
    }
}

fn map_keycode(code: u16, shift: bool, ctrl: bool, keymap: KeymapMode) -> Option<u8> {
    if ctrl {
        return match code {
            46 => Some(0x03), // Ctrl-C: emergency quit
            32 => Some(0x04), // Ctrl-D: emergency quit
            49 => Some(0x0e), // Ctrl-N: newer messages
            25 => Some(0x10), // Ctrl-P: older messages
            _ => None,
        };
    }
    let us = keymap == KeymapMode::En;
    let key = match code {
        2 => if shift { b'!' } else { b'1' },
        3 => if shift { if us { b'@' } else { b'"' } } else { b'2' },
        4 => if shift { b'#' } else { b'3' },
        5 => if shift { b'$' } else { b'4' },
        6 => if shift { b'%' } else { b'5' },
        7 => if shift { if us { b'^' } else { b'&' } } else { b'6' },
        8 => if shift { if us { b'&' } else { b'/' } } else { b'7' },
        9 => if shift { if us { b'*' } else { b'(' } } else { b'8' },
        10 => if shift { if us { b'(' } else { b')' } } else { b'9' },
        11 => if shift { if us { b')' } else { b'=' } } else { b'0' },
        16 => if shift { b'Q' } else { b'q' },
        17 => if shift { b'W' } else { b'w' },
        18 => if shift { b'E' } else { b'e' },
        19 => if shift { b'R' } else { b'r' },
        20 => if shift { b'T' } else { b't' },
        21 => if shift { b'Y' } else { b'y' },
        22 => if shift { b'U' } else { b'u' },
        23 => if shift { b'I' } else { b'i' },
        24 => if shift { b'O' } else { b'o' },
        25 => if shift { b'P' } else { b'p' },
        30 => if shift { b'A' } else { b'a' },
        31 => if shift { b'S' } else { b's' },
        32 => if shift { b'D' } else { b'd' },
        33 => if shift { b'F' } else { b'f' },
        34 => if shift { b'G' } else { b'g' },
        35 => if shift { b'H' } else { b'h' },
        36 => if shift { b'J' } else { b'j' },
        37 => if shift { b'K' } else { b'k' },
        38 => if shift { b'L' } else { b'l' },
        44 => if shift { b'Z' } else { b'z' },
        45 => if shift { b'X' } else { b'x' },
        46 => if shift { b'C' } else { b'c' },
        47 => if shift { b'V' } else { b'v' },
        48 => if shift { b'B' } else { b'b' },
        49 => if shift { b'N' } else { b'n' },
        50 => if shift { b'M' } else { b'm' },
        // Punctuation used by the game and by NetHack-style commands.
        12 => if us {
            if shift { b'_' } else { b'-' }
        } else if shift {
            b'?'
        } else {
            b'+'
        },
        13 => if us {
            if shift { b'+' } else { b'=' }
        } else if shift {
            b'`'
        } else {
            b'\\'
        },
        26 => if shift { b'{' } else { b'[' },
        27 => if shift { b'}' } else { b']' },
        39 => if shift { b':' } else { b';' },
        40 => if shift { b'"' } else { b'\'' },
        // Grave/ISO key. QEMU's Cocoa backend may report the Norwegian
        // < / > key as either the ISO keycode (86) or grave (41), so the
        // Norwegian layout maps both to < / >.
        41 => if us {
            if shift { b'~' } else { b'`' }
        } else if shift {
            b'>'
        } else {
            b'<'
        },
        43 => if shift { b'|' } else { b'\\' },
        51 => if us {
            if shift { b'<' } else { b',' }
        } else if shift {
            b';'
        } else {
            b','
        },
        52 => if us {
            if shift { b'>' } else { b'.' }
        } else if shift {
            b':'
        } else {
            b'.'
        },
        53 => if us {
            if shift { b'?' } else { b'/' }
        } else if shift {
            b'_'
        } else {
            b'-'
        },
        // ISO key between left Shift and Z: < / > on a Norwegian layout.
        86 => if us {
            if shift { b'|' } else { b'\\' }
        } else if shift {
            b'>'
        } else {
            b'<'
        },
        28 | 96 => b'\n', // Return and keypad Enter
        1 => 0x1b, // Escape
        14 => 0x08, // Backspace, used while editing extended commands.
        57 => b' ',

        // Arrow keys (Linux evdev KEY_LEFT/UP/RIGHT/DOWN). Shift+arrow is
        // passed as a distinct control byte for the autorun command.
        105 => if shift { 0x11 } else { b'h' },
        103 => if shift { 0x13 } else { b'k' },
        106 => if shift { 0x12 } else { b'l' },
        108 => if shift { 0x14 } else { b'j' },

        // Numpad digits (KEY_KP1..KEY_KP9). The raw evdev keycode is the same
        // whether NumLock is on or off, so these double as navigation keys.
        // Shift+Numpad is passed as the distinct control byte for autorun,
        // matching Shift+Arrow.
        79 => if shift { 0x17 } else { b'1' }, // KP1 / End: down-left
        80 => if shift { 0x14 } else { b'2' }, // KP2: down
        81 => if shift { 0x18 } else { b'3' }, // KP3 / PageDown: down-right
        75 => if shift { 0x11 } else { b'4' }, // KP4: left
        76 => b'5', // KP5
        77 => if shift { 0x12 } else { b'6' }, // KP6: right
        71 => if shift { 0x15 } else { b'7' }, // KP7 / Home: up-left
        72 => if shift { 0x13 } else { b'8' }, // KP8: up
        73 => if shift { 0x16 } else { b'9' }, // KP9 / PageUp: up-right

        // Dedicated numpad navigation keys when NumLock is off.
        107 => if shift { 0x17 } else { b'1' }, // End
        109 => if shift { 0x18 } else { b'3' }, // PageDown
        102 => if shift { 0x15 } else { b'7' }, // Home
        104 => if shift { 0x16 } else { b'9' }, // PageUp
        _ => return None,
    };
    // The game's byte-oriented console supports ASCII plus backspace;
    // ignore symbols outside that range (e.g. the currency sign on the
    // Norwegian number row).
    if !(key == 0x08
        || key == 0x1b
        || key == b'\n'
        || matches!(key, 0x03 | 0x04 | 0x0e | 0x10)
        || (0x11..=0x18).contains(&key)
        || (0x20..=0x7e).contains(&key))
    {
        return None;
    }
    Some(key)
}

struct FramebufferSurface<'a> {
    width: u32,
    height: u32,
    fb: &'a mut [u8],
    origin_x: i32,
    origin_y: i32,
    scale: u32,
}

impl OriginDimensions for FramebufferSurface<'_> {
    fn size(&self) -> Size {
        Size::new(self.width, self.height)
    }
}

impl DrawTarget for FramebufferSurface<'_> {
    type Color = Rgb888;
    type Error = Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        let width = self.width as i32;
        let height = self.height as i32;
        let stride = self.width as usize * 4;

        let scale = self.scale.max(1) as i32;
        for Pixel(point, color) in pixels {
            let base_x = self.origin_x + point.x * scale;
            let base_y = self.origin_y + point.y * scale;
            for dy in 0..scale {
                let y = base_y + dy;
                if y < 0 || y >= height {
                    continue;
                }
                for dx in 0..scale {
                    let x = base_x + dx;
                    if x < 0 || x >= width {
                        continue;
                    }
                    let offset = (y as usize) * stride + (x as usize) * 4;
                    self.fb[offset] = color.b();
                    self.fb[offset + 1] = color.g();
                    self.fb[offset + 2] = color.r();
                    self.fb[offset + 3] = 0xff;
                }
            }
        }

        Ok(())
    }
}
