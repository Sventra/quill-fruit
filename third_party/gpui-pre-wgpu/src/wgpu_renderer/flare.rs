// Added by the Quill project (2026). See third_party/gpui-pre-wgpu/QUILL-CHANGES.md.
//! QUILL: the flare (`FlareQuad`), Quill's Fruit design background, drawn by
//! its own shader (`shaders_flare.wgsl`) inside the frame's pass.
//!
//! The pipeline is built on the first frame with a flare, inside error
//! scopes: a shader the backend rejects is logged once and the flare is not
//! drawn for the rest of the renderer's life (the still picture under it
//! shows). The texture instance transport (WebGL) carries no flare either.

use super::WgpuRendererCore;
use anyhow::{Result, anyhow};
use gpui::{FlareQuad, Scene};
use std::ops::Range;

const FLARE_SHADERS: &str = concat!(
    include_str!("../shaders.wgsl"),
    include_str!("../shaders_storage.wgsl"),
    include_str!("../shaders_flare.wgsl"),
);

/// The pipeline, once built, for the blend it was built with.
#[derive(Default)]
pub(super) enum FlareState {
    #[default]
    Unbuilt,
    Built {
        premultiplied_alpha: bool,
        pipeline: wgpu::RenderPipeline,
        layout: wgpu::BindGroupLayout,
    },
    Failed,
}

/// What a frame's flare batches draw with.
pub(super) struct FlareFrame {
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
}

fn build(
    device: &wgpu::Device,
    globals_layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
    premultiplied_alpha: bool,
) -> Result<(wgpu::RenderPipeline, wgpu::BindGroupLayout)> {
    let internal = device.push_error_scope(wgpu::ErrorFilter::Internal);
    let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("flare_shaders"),
        source: wgpu::ShaderSource::Wgsl(FLARE_SHADERS.into()),
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("flare_layout"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 4,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("flares"),
        bind_group_layouts: &[Some(globals_layout), Some(&layout)],
        immediate_size: 0,
    });
    let blend = if premultiplied_alpha {
        wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING
    } else {
        wgpu::BlendState::ALPHA_BLENDING
    };
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("flares"),
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_flare"),
            buffers: &[],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_flare"),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(blend),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        primitive: wgpu::PrimitiveState {
            topology: wgpu::PrimitiveTopology::TriangleStrip,
            ..Default::default()
        },
        // The frame's pass has a depth attachment; the flare tests none.
        depth_stencil: Some(wgpu::DepthStencilState {
            format: super::DEPTH_FORMAT,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState::default(),
        multiview_mask: None,
        cache: None,
    });
    let validation = gpui::block_on(validation.pop());
    let internal = gpui::block_on(internal.pop());
    match validation.or(internal) {
        Some(error) => Err(anyhow!("{error}")),
        None => Ok((pipeline, layout)),
    }
}

impl WgpuRendererCore {
    /// The pipeline for `premultiplied_alpha`, built the first time.
    fn flare_pipeline(
        &mut self,
        premultiplied_alpha: bool,
    ) -> Option<(wgpu::RenderPipeline, wgpu::BindGroupLayout)> {
        if cfg!(target_family = "wasm") || self.uses_texture_instance_data {
            return None;
        }
        match &self.resources.flare {
            FlareState::Built {
                premultiplied_alpha: built_for,
                pipeline,
                layout,
            } if *built_for == premultiplied_alpha => {
                return Some((pipeline.clone(), layout.clone()));
            }
            FlareState::Failed => return None,
            FlareState::Unbuilt | FlareState::Built { .. } => {}
        }
        let format = self.target_format;
        let resources = &mut self.resources;
        match build(
            &resources.device,
            &resources.bind_group_layouts.globals,
            format,
            premultiplied_alpha,
        ) {
            Ok((pipeline, layout)) => {
                resources.flare = FlareState::Built {
                    premultiplied_alpha,
                    pipeline: pipeline.clone(),
                    layout: layout.clone(),
                };
                Some((pipeline, layout))
            }
            Err(error) => {
                log::error!("the flare can't be drawn: its pipeline did not build: {error:#}");
                resources.flare = FlareState::Failed;
                None
            }
        }
    }

    /// Writes the frame's flares and binds them; `None` when it has none or
    /// can't draw them.
    pub(super) fn plan_flares(
        &mut self,
        scene: &Scene,
        instance_offset: &mut u64,
        premultiplied_alpha: bool,
    ) -> Result<Option<FlareFrame>> {
        if scene.flares.is_empty() {
            return Ok(None);
        }
        let Some((pipeline, layout)) = self.flare_pipeline(premultiplied_alpha) else {
            return Ok(None);
        };
        let Some(data) = self.write_lens_storage::<FlareQuad>(instance_offset, &scene.flares)? else {
            return Ok(None);
        };
        let bind_group = self
            .resources
            .device
            .create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("flare_bind_group"),
                layout: &layout,
                entries: &[data.binding(4)],
            });
        Ok(Some(FlareFrame {
            pipeline,
            bind_group,
        }))
    }

    /// Draws flares `range` of the frame into its pass.
    pub(super) fn draw_flares(
        &self,
        frame: Option<&FlareFrame>,
        range: Range<usize>,
        pass: &mut wgpu::RenderPass<'_>,
    ) {
        let Some(frame) = frame else {
            return;
        };
        if range.is_empty() {
            return;
        }
        let (start, end) = (
            u32::try_from(range.start).unwrap_or(u32::MAX),
            u32::try_from(range.end).unwrap_or(u32::MAX),
        );
        pass.set_pipeline(&frame.pipeline);
        pass.set_bind_group(0, &self.resources.globals_bind_group, &[]);
        pass.set_bind_group(1, &frame.bind_group, &[]);
        pass.draw(0..4, start..end);
    }
}

#[cfg(test)]
mod tests {
    use super::FLARE_SHADERS;

    #[test]
    fn the_flare_shader_is_valid_wgsl() {
        let module = naga::front::wgsl::parse_str(FLARE_SHADERS).expect("shader should parse");
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("shader should validate");
    }
}
