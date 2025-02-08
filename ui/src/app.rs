use crate::egui_tools::EguiRenderer;
use egui_wgpu::wgpu::SurfaceError;
use egui_wgpu::{wgpu, ScreenDescriptor};
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};

/// Holds all the WGPU objects (device, queue, surface) plus the EguiRenderer instance.
pub struct AppState {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub surface_config: wgpu::SurfaceConfiguration,
    pub surface: wgpu::Surface<'static>,
    pub scale_factor: f32,
    pub egui_renderer: EguiRenderer,
}

impl AppState {
    /// Creates a new `AppState` by picking an adapter, creating a device/queue,
    /// configuring the swapchain, etc.
    async fn new(
        instance: &wgpu::Instance,
        surface: wgpu::Surface<'static>,
        window: &Window,
        width: u32,
        height: u32,
    ) -> Self {
        // 1. Choose a GPU adapter. (power_preference defaults to e.g. HighPerformance or LowPower).
        let power_pref = wgpu::PowerPreference::default();
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: power_pref,
                force_fallback_adapter: false,
                compatible_surface: Some(&surface),
            })
            .await
            .expect("Failed to find an appropriate adapter");

        // 2. Request specific features, e.g. no special features in this example.
        let features = wgpu::Features::empty();

        // 3. Acquire the Device and Queue from the adapter. (Asynchronous.)
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: None,
                    required_features: features,
                    required_limits: Default::default(),
                    memory_hints: Default::default(),
                },
                None,
            )
            .await
            .expect("Failed to create device");

        // 4. Query the surface (swapchain) capabilities on this adapter.
        let swapchain_capabilities = surface.get_capabilities(&adapter);

        // 5. Pick a color format for the texture. (Often Bgra8UnormSrgb or Rgba8UnormSrgb.)
        let selected_format = wgpu::TextureFormat::Bgra8UnormSrgb;
        let swapchain_format = swapchain_capabilities
            .formats
            .iter()
            .find(|d| **d == selected_format)
            .expect("failed to select proper surface texture format!");

        // 6. Build a wgpu::SurfaceConfiguration describing how frames are presented.
        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: *swapchain_format,
            width,
            height,
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 0,
            alpha_mode: swapchain_capabilities.alpha_modes[0],
            view_formats: vec![],
        };

        // 7. "Configure" the surface. This effectively creates the swapchain resources.
        surface.configure(&device, &surface_config);

        // 8. Create an EguiRenderer that matches the chosen format and references the window.
        let egui_renderer = EguiRenderer::new(&device, surface_config.format, None, 1, window);

        // 9. In this example, we start the custom scale_factor at 1.0. 
        //    (We let the user adjust it with +/- inside the UI.)
        let scale_factor = 1.0;

        Self {
            device,
            queue,
            surface,
            surface_config,
            egui_renderer,
            scale_factor,
        }
    }

    /// Called whenever the window is resized, to reconfigure the swapchain.
    fn resize_surface(&mut self, width: u32, height: u32) {
        self.surface_config.width = width;
        self.surface_config.height = height;
        self.surface.configure(&self.device, &self.surface_config);
    }
}

/// This is the main application object which is attached to the winit event loop.
pub struct App {
    instance: wgpu::Instance,
    state: Option<AppState>,
    window: Option<Arc<Window>>,
}

impl App {
    /// Creates a new App with a WGPU Instance. We don't create a window or surface yet.
    pub fn new() -> Self {
        let instance = egui_wgpu::wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        Self {
            instance,
            state: None,
            window: None,
        }
    }

    /// This is called once the window is created or resumed, so we can set up WGPU + Egui.
    async fn set_window(&mut self, window: Window) {
        // 1. Convert the winit Window into an Arc, so we can clone it easily.
        let window = Arc::new(window);

        // 2. We pick an initial size (1360x768) and request it from winit.
        let initial_width = 1360;
        let initial_height = 768;
        let _ = window.request_inner_size(PhysicalSize::new(initial_width, initial_height));

        // 3. Create a WGPU surface from the window. (Platform-specific, e.g. Wayland, Windows, etc.)
        let surface = self
            .instance
            .create_surface(window.clone())
            .expect("Failed to create surface!");

        // 4. Build our `AppState` with all WGPU resources plus an EguiRenderer instance.
        //    Notice there's a small bug: `initial_width` and `initial_width` are used,
        //    probably you intended `initial_width, initial_height`.
        let state = AppState::new(
            &self.instance,
            surface,
            &window,
            initial_width,
            initial_width,  // Possibly a small mistake, might want 'initial_height' here.
        )
        .await;

        // 5. Store the window and state inside self, so we can reference them later.
        self.window.get_or_insert(window);
        self.state.get_or_insert(state);
    }

    /// Called whenever the system sends a `Resized(...)` event.
    fn handle_resized(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            // We only reconfigure if width/height are > 0, else we might be minimized.
            self.state.as_mut().unwrap().resize_surface(width, height);
        }
    }

    /// Called whenever the system wants us to redraw. Usually triggered by RedrawRequested.
    fn handle_redraw(&mut self) {
        // If the window is minimized, we skip drawing to avoid errors or wasted resources.
        if let Some(window) = &self.window {
            if let Some(is_minimized) = window.is_minimized() {
                if is_minimized {
                    println!("Window is minimized");
                    return;
                }
            }
        }

        let state = self.state.as_mut().unwrap();

        // 1. Prepare a ScreenDescriptor for Egui. 
        //    This includes the size in pixels and the "pixels_per_point" scaling.
        let screen_descriptor = ScreenDescriptor {
            size_in_pixels: [state.surface_config.width, state.surface_config.height],
            pixels_per_point: self.window.as_ref().unwrap().scale_factor() as f32
                * state.scale_factor,
        };

        // 2. Acquire the "next" swapchain image (surface texture).
        let surface_texture = state.surface.get_current_texture();
        match surface_texture {
            Err(SurfaceError::Outdated) => {
                // "Outdated" can happen when window is resized or minimized,
                // so we just ignore it and try again next frame.
                println!("wgpu surface outdated");
                return;
            }
            Err(_) => {
                // For any other error, we'll just panic. But your code tries again anyway. 
                surface_texture.expect("Failed to acquire next swap chain texture");
                return;
            }
            Ok(_) => {}
        };

        let surface_texture = surface_texture.unwrap();

        // 3. Create a texture view from the surface texture, to render into.
        let surface_view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // 4. We create a wgpu::CommandEncoder to record rendering commands.
        let mut encoder = state
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });

        // 5. Begin Egui frame:
        {
            let window = self.window.as_ref().unwrap();
            state.egui_renderer.begin_frame(window);

            // 6. Build our Egui UI by describing windows, buttons, etc.
            egui::Window::new("winit + egui + wgpu says hello!")
                .resizable(true)
                .vscroll(true)
                .default_open(false)
                .show(state.egui_renderer.context(), |ui| {
                    ui.label("Label!");

                    if ui.button("Button!").clicked() {
                        println!("boom!")
                    }

                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(format!(
                            "Pixels per point: {}",
                            state.egui_renderer.context().pixels_per_point()
                        ));
                        if ui.button("-").clicked() {
                            state.scale_factor = (state.scale_factor - 0.1).max(0.3);
                        }
                        if ui.button("+").clicked() {
                            state.scale_factor = (state.scale_factor + 0.1).min(3.0);
                        }
                    });
                });

            // 7. After we’re done building Egui’s UI, let Egui generate its draw commands and 
            //    feed them into the EguiRenderer so it can draw them on our surface_view.
            state.egui_renderer.end_frame_and_draw(
                &state.device,
                &state.queue,
                &mut encoder,
                window,
                &surface_view,
                screen_descriptor,
            );
        }

        // 8. Submit the queue of commands so the GPU actually executes them.
        state.queue.submit(Some(encoder.finish()));

        // 9. Present the rendered texture to the screen.
        surface_texture.present();
    }
}

/// `ApplicationHandler` is presumably a custom trait you added that winit’s event loop calls into.
impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        // Called when the app is resumed (e.g. on startup).
        // We create a winit Window and let set_window() do the rest.
        let window = event_loop
            .create_window(Window::default_attributes())
            .unwrap();
        pollster::block_on(self.set_window(window));
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        // 1. Forward the event to Egui so it can handle pointer movement, 
        //    keyboard input, etc.
        self.state
            .as_mut()
            .unwrap()
            .egui_renderer
            .handle_input(self.window.as_ref().unwrap(), &event);

        // 2. Then respond to specific window events ourselves:
        match event {
            WindowEvent::CloseRequested => {
                println!("The close button was pressed; stopping");
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                // Whenever a redraw is requested, we do our drawing routine 
                // and then request another redraw for continuous animations.
                self.handle_redraw();
                self.window.as_ref().unwrap().request_redraw();
            }
            WindowEvent::Resized(new_size) => {
                self.handle_resized(new_size.width, new_size.height);
            }
            _ => (),
        }
    }
}

