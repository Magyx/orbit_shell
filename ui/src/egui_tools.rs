use egui::Context;
use egui_wgpu::wgpu::{CommandEncoder, Device, Queue, StoreOp, TextureFormat, TextureView};
use egui_wgpu::{wgpu, Renderer, ScreenDescriptor};
use egui_winit::State;
use winit::event::WindowEvent;
use winit::window::Window;

/// A helper struct that holds all Egui-related objects to integrate with WGPU.
pub struct EguiRenderer {
    state: State,       // egui_winit::State, which handles input & high-level management
    renderer: Renderer, // egui_wgpu::Renderer, does the actual GPU drawing
    frame_started: bool,
}

impl EguiRenderer {
    /// Allows external code to get a reference to the Egui Context to build UIs.
    pub fn context(&self) -> &Context {
        self.state.egui_ctx()
    }

    /// Sets up the renderer. 
    /// `device` is the WGPU device,
    /// `output_color_format` is the WGPU surface format,
    /// `output_depth_format` is optional if you want 3D + Egui combined.
    /// `msaa_samples` is how many MSAA samples you want (1 = no MSAA).
    /// `window` is used by egui_winit to figure out initial scale, etc.
    pub fn new(
        device: &Device,
        output_color_format: TextureFormat,
        output_depth_format: Option<TextureFormat>,
        msaa_samples: u32,
        window: &Window,
    ) -> EguiRenderer {
        let egui_context = Context::default();

        // `State::new` sets up Egui for Winit input, scale factor, etc.
        let egui_state = egui_winit::State::new(
            egui_context,
            egui::viewport::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            None,
            Some(2 * 1024), // you can specify a default "max texture dimension" for fonts, etc.
        );

        // `Renderer::new` sets up the GPU pipeline for Egui.
        let egui_renderer = Renderer::new(
            device,
            output_color_format,
            output_depth_format,
            msaa_samples,
            true,
        );

        EguiRenderer {
            state: egui_state,
            renderer: egui_renderer,
            frame_started: false,
        }
    }

    /// Forward Winit window events to Egui’s input system.
    pub fn handle_input(&mut self, window: &Window, event: &WindowEvent) {
        let _ = self.state.on_window_event(window, event);
    }

    /// Helper to update Egui’s scale factor. (Currently called inside end_frame_and_draw.)
    pub fn ppp(&mut self, v: f32) {
        self.context().set_pixels_per_point(v);
    }

    /// Tells Egui to begin a new frame: it processes all pending inputs at this time.
    pub fn begin_frame(&mut self, window: &Window) {
        let raw_input = self.state.take_egui_input(window);
        self.state.egui_ctx().begin_pass(raw_input);
        self.frame_started = true;
    }

    /// Finishes the Egui frame, collects all the draw commands, and issues them to WGPU.
    pub fn end_frame_and_draw(
        &mut self,
        device: &Device,
        queue: &Queue,
        encoder: &mut CommandEncoder,
        window: &Window,
        window_surface_view: &TextureView,
        screen_descriptor: ScreenDescriptor,
    ) {
        if !self.frame_started {
            panic!("begin_frame must be called before end_frame_and_draw can be called!");
        }

        // 1. Update Egui’s pixels_per_point to match the actual scale factor.
        self.ppp(screen_descriptor.pixels_per_point);

        // 2. Finalize Egui’s shapes for this frame.
        let full_output = self.state.egui_ctx().end_pass();

        // 3. Let Egui handle copying text to the clipboard, or any other OS operations.
        self.state
            .handle_platform_output(window, full_output.platform_output);

        // 4. Tesselate Egui shapes → Triangles so the GPU can render them.
        let tris = self
            .state
            .egui_ctx()
            .tessellate(full_output.shapes, self.state.egui_ctx().pixels_per_point());

        // 5. Upload any changed or new textures (like fonts, images) to the GPU.
        for (id, image_delta) in &full_output.textures_delta.set {
            self.renderer
                .update_texture(device, queue, *id, image_delta);
        }

        // 6. Update GPU buffers to store the newly tesselated geometry of Egui.
        self.renderer
            .update_buffers(device, queue, encoder, &tris, &screen_descriptor);

        // 7. Begin a WGPU render pass for the final drawing.
        let rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: window_surface_view,
                resolve_target: None,
                ops: egui_wgpu::wgpu::Operations {
                    load: egui_wgpu::wgpu::LoadOp::Load,
                    store: StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            label: Some("egui main render pass"),
            occlusion_query_set: None,
        });

        // 8. Draw Egui's triangles.
        self.renderer
            .render(&mut rpass.forget_lifetime(), &tris, &screen_descriptor);

        // 9. Free any textures that are no longer needed by Egui.
        for x in &full_output.textures_delta.free {
            self.renderer.free_texture(x)
        }

        self.frame_started = false;
    }
}

