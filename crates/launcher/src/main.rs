//! recomp-launcher — Mario & Luigi: Superstar Saga (USA) native recomp launcher
//!
//! Pure Rust implementation: runtime ABI + translated sprite code + dispatch loop.
//! No emulation — the GBA ROM code is translated to Rust by c2rust and runs
//! directly on this native runtime.

mod renderer;

use mlss_recomp_rt::*;
use mlss_recomp_rt::dispatch_lookup;

use mlss_gba::{Gba, FrameSink, FrameBuffer, Input};
use mlss_ppu;
use winit::event_loop::EventLoop;
use winit::window::{Window, WindowBuilder};
use winit::event::{Event, WindowEvent, KeyEvent};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::application::ApplicationHandler;
use pollster::block_on;

struct App {
    gba: Option<Gba>,
    window: Option<Window>,
    renderer: Option<renderer::Renderer>,
    instance: wgpu::Instance,
    frame_count: u64,
}

impl App {
    fn new() -> Self {
        Self {
            gba: None,
            window: None,
            renderer: None,
            instance: wgpu::Instance::new(wgpu::InstanceDescriptor {
                backends: wgpu::Backends::PRIMARY,
                ..Default::default()
            }),
            frame_count: 0,
        }
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let window = event_loop.create_window(Window::default_attributes()
                .with_title("Mario & Luigi: Superstar Saga — Native Recomp")
                .with_inner_size(winit::dpi::PhysicalSize::new(480, 320))
            ).unwrap();
            let window_ptr: *mut Window = Box::into_raw(Box::new(window));
            let surface = self.instance.create_surface(unsafe { &*window_ptr }).unwrap();
            self.window = Some(unsafe { std::ptr::read(window_ptr) });

            // Create GBA hardware with ROM
            let rom = load_rom();
            let mut gba = Gba::new(rom);
            gba.boot();

            // Initialize CPU state - start at entry point 0x080000C0 (ARM mode)
            unsafe {
                g_cpu.R[15] = 0x080000C0;
                g_cpu.cpsr = 0xD3; // ARM mode, IRQ/FIQ disabled, System mode
            }

            // Set GBA hardware for runtime
            let gba_ptr = &mut gba as *mut _;
            runtime_set_gba_hardware(gba_ptr);

            // Initialize renderer with the surface
            let surface = self.window.as_ref().unwrap().create_surface(&self.instance).unwrap();
            self.renderer = Some(pollster::block_on(renderer::Renderer::new(surface, 480, 320)).unwrap());
            self.gba = Some(gba);
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window_id: winit::window::WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size.width, size.height);
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let Some(gba) = &mut self.gba {
                    update_input(&mut gba.input, &event);
                }
            }
            WindowEvent::RedrawRequested => {
                if let Some(gba) = &mut self.gba {
                    run_frame(gba);

                    if let Some(renderer) = &mut self.renderer {
                        let frame_data = &gba.fb.0;
                        if let Err(e) = renderer.render(frame_data) {
                            eprintln!("Render error: {:?}", e);
                        }
                    }

                    self.frame_count += 1;
                    if self.frame_count % 60 == 0 {
                        let mode_bits = unsafe { g_cpu.cpsr & 0x1F };
                        let mode_str = match mode_bits {
                            0x10 => "User",
                            0x11 => "FIQ",
                            0x12 => "IRQ",
                            0x13 => "Supervisor",
                            0x17 => "Abort",
                            0x1B => "Undefined",
                            0x1F => "System",
                            _ => "Unknown",
                        };
                        eprintln!("Frame {}: PC={:08X}, Mode={}", self.frame_count, unsafe { g_cpu.R[15] }, mode_str);
                    }
                }

                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

fn load_rom() -> Vec<u8> {
    let paths = [
        "mlss.gba",
        "Mario & Luigi - Superstar Saga (USA).gba",
        "../mlss.gba",
        "../../mlss.gba",
    ];

    for path in &paths {
        if let Ok(rom) = std::fs::read(path) {
            if rom.len() >= 0x2000000 {
                eprintln!("Loaded ROM from {} ({} bytes)", path, rom.len());
                return rom;
            }
        }
    }

    eprintln!("WARNING: No ROM found, using empty ROM");
    vec![0; 0x2000000]
}

fn update_input(input: &mut Input, event: &winit::event::KeyEvent) {
    use winit::keyboard::{KeyCode, PhysicalKey};
    use winit::event::ElementState;

    let pressed = matches!(event.state, ElementState::Pressed);

    match event.physical_key {
        PhysicalKey::Code(KeyCode::KeyZ) => input.a = pressed,
        PhysicalKey::Code(KeyCode::KeyX) => input.b = pressed,
        PhysicalKey::Code(KeyCode::ShiftLeft) => input.select = pressed,
        PhysicalKey::Code(KeyCode::Enter) => input.start = pressed,
        PhysicalKey::Code(KeyCode::ArrowRight) => input.right = pressed,
        PhysicalKey::Code(KeyCode::ArrowLeft) => input.left = pressed,
        PhysicalKey::Code(KeyCode::ArrowUp) => input.up = pressed,
        PhysicalKey::Code(KeyCode::ArrowDown) => input.down = pressed,
        PhysicalKey::Code(KeyCode::KeyA) => input.r = pressed,
        PhysicalKey::Code(KeyCode::KeyS) => input.l = pressed,
        _ => {}
    }
}

fn run_frame(gba: &mut Gba) {
    dispatch_loop();
    gba.sync(mlss_gba::CYCLES_PER_FRAME);
    gba.fb.0.fill(0);
    mlss_ppu::render_frame(&gba.io.b, &gba.pal, &gba.vram, &gba.oam, &mut gba.fb.0);
    gba.frame_ready = true;
}

fn main() {
    env_logger::init();
    let event_loop = EventLoop::new().unwrap();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::default());
    let mut app = App {
        window: None,
        renderer: None,
        instance,
        gba: None,
        frame_count: 0,
    };
    event_loop.run_app(&mut app).unwrap();
}