use orbit_api::ui::render::pipeline::prelude::*;

#[derive(Pipeline)]
#[ui(crate = "orbit_api::ui")]
pub struct BlurPipeline {
    render_pipeline: Option<wgpu::RenderPipeline>,
    layout: Option<wgpu::PipelineLayout>,
    geometry: QuadGeometry,
}

impl Pipeline for BlurPipeline {
    fn new(ctx: &PipelineCtx) -> Self {
        let mut pipeline = Self {
            render_pipeline: None,
            layout: None,
            geometry: QuadGeometry::new(&ctx.gpu.device),
        };
        pipeline.reload(ctx);
        pipeline
    }

    fn reload(&mut self, ctx: &PipelineCtx) {
        let &PipelineCtx {
            gpu,
            texture_bgl,
            immediate_size,
            ..
        } = ctx;
        let shader_module = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("Blur Shader"),
                source: wgpu::ShaderSource::Wgsl(
                    include_str!("../shaders/blur_shader.wgsl").into(),
                ),
            });

        let layout = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Blur Render Pipeline Layout"),
                bind_group_layouts: &[Some(texture_bgl)],
                immediate_size,
            });
        self.layout = Some(layout);

        self.render_pipeline = Some(ctx.create_render_pipeline(wgpu::RenderPipelineDescriptor {
            label: Some("Blur Render Pipeline"),
            layout: self.layout.as_ref(),
            vertex: wgpu::VertexState {
                module: &shader_module,
                entry_point: Some("vs_main"),
                buffers: &[Some(Vertex::layout()), Some(Primitive::layout())],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader_module,
                entry_point: Some("fs_main"),
                targets: &[Some(ctx.color_target(None))],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        }));
    }

    fn bind(&mut self, ctx: &DrawCtx, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_bind_group(0, ctx.textures, &[]);
        pass.set_pipeline(self.render_pipeline.as_ref().unwrap());
        pass.set_immediates(0, bytemuck::bytes_of(ctx.globals));
        self.geometry.bind(pass);
    }

    fn draw(&mut self, ctx: &DrawCtx, pass: &mut wgpu::RenderPass<'_>, batch: &Batch) {
        self.geometry
            .draw(pass, ctx.instances, batch.byte_offset, batch.count);
    }
}
