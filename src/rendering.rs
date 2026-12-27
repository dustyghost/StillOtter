//! Shared renderer selection for the app and documentation captures.
//! wgpu uses native modern APIs; Glow is an explicit compatibility option.
use eframe::Renderer;

pub fn renderer(args: impl IntoIterator<Item = String>) -> Result<Renderer, String> {
    let mut selected = Renderer::Wgpu;
    for arg in args {
        if arg == "--renderer" {
            return Err("Use --renderer=wgpu or --renderer=opengl".into());
        }
        let Some(value) = arg.strip_prefix("--renderer=") else {
            continue;
        };
        selected = match value {
            "wgpu" => Renderer::Wgpu,
            #[cfg(feature = "opengl")]
            "opengl" => Renderer::Glow,
            #[cfg(not(feature = "opengl"))]
            "opengl" => return Err(
                "This build omits OpenGL. Rebuild with --features opengl to enable the fallback."
                    .into(),
            ),
            _ => {
                return Err(format!(
                    "Unknown renderer '{value}'. Use --renderer=wgpu or --renderer=opengl."
                ));
            }
        };
    }
    Ok(selected)
}

/// Use the operating system's native modern API, rather than selecting between
/// Vulkan and DX12 on Windows based on adapter enumeration order.
pub fn configuration() -> eframe::egui_wgpu::WgpuConfiguration {
    let mut setup = eframe::egui_wgpu::WgpuSetupCreateNew::default();
    setup.instance_descriptor.backends = if cfg!(target_os = "windows") {
        wgpu::Backends::DX12
    } else if cfg!(target_os = "macos") {
        wgpu::Backends::METAL
    } else {
        wgpu::Backends::VULKAN
    };
    eframe::egui_wgpu::WgpuConfiguration {
        wgpu_setup: setup.into(),
        ..Default::default()
    }
}

pub fn report(cc: &eframe::CreationContext<'_>) {
    if let Some(state) = &cc.wgpu_render_state {
        let info = state.adapter.get_info();
        println!(
            "STILLOTTER_RENDERER: wgpu/{:?} ({})",
            info.backend, info.name
        );
    } else {
        println!("STILLOTTER_RENDERER: OpenGL");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn select(args: &[&str]) -> Result<Renderer, String> {
        renderer(args.iter().map(|s| s.to_string()))
    }
    #[test]
    fn launch_defaults_to_wgpu_and_preserves_the_smoke_option() {
        assert_eq!(select(&[]).unwrap(), Renderer::Wgpu);
        assert_eq!(select(&["--smoke-test"]).unwrap(), Renderer::Wgpu);
        assert_eq!(select(&["--renderer=wgpu"]).unwrap(), Renderer::Wgpu);
        assert!(select(&["--renderer=unknown"]).is_err());
        assert!(select(&["--renderer"]).is_err());
        let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = configuration().wgpu_setup else {
            panic!("Launch must create its own renderer");
        };
        let expected = if cfg!(target_os = "windows") {
            wgpu::Backends::DX12
        } else if cfg!(target_os = "macos") {
            wgpu::Backends::METAL
        } else {
            wgpu::Backends::VULKAN
        };
        assert_eq!(setup.instance_descriptor.backends, expected);
    }
    #[test]
    fn opengl_is_explicit_and_unavailable_builds_report_an_error() {
        #[cfg(feature = "opengl")]
        assert_eq!(select(&["--renderer=opengl"]).unwrap(), Renderer::Glow);
        #[cfg(not(feature = "opengl"))]
        assert!(
            select(&["--renderer=opengl"])
                .unwrap_err()
                .contains("omits OpenGL")
        );
    }
}
