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

pub fn report(cc: &eframe::CreationContext<'_>) {
    if let Some(state) = &cc.wgpu_render_state {
        let info = state.adapter.get_info();
        println!(
            "STILLROOM_RENDERER: wgpu/{:?} ({})",
            info.backend, info.name
        );
    } else {
        println!("STILLROOM_RENDERER: OpenGL");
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
