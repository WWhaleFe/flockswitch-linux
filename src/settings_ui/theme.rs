//! Desktop appearance fallback for compositors that do not report a winit theme.
use super::*;
use std::sync::atomic::AtomicU8;

pub(super) struct ThemeWatch {
    scheme: Arc<AtomicU8>,
    alive: Arc<AtomicBool>,
}

impl ThemeWatch {
    pub(super) fn new(ctx: &egui::Context) -> Self {
        let scheme = Arc::new(AtomicU8::new(0));
        let alive = Arc::new(AtomicBool::new(true));
        if shots::active() { return Self { scheme, alive }; }
        let (value, running, ctx) = (scheme.clone(), alive.clone(), ctx.clone());
        std::thread::spawn(move || {
            async_io::block_on(async {
                use ashpd::desktop::settings::{ColorScheme, Settings};
                use futures_util::{StreamExt, FutureExt};
                let Some(Ok(portal)) = crate::edge_wayland::within(Duration::from_secs(3), Settings::new()).await else { return };
                // Subscribe before reading, so a change during the initial read is retained.
                let Some(Ok(changes)) = crate::edge_wayland::within(Duration::from_secs(3), portal.receive_color_scheme_changed()).await else { return };
                let mut changes = changes.boxed();
                let publish = |color| {
                    value.store(if color == ColorScheme::PreferLight { 2 } else { 1 }, Ordering::Relaxed);
                    ctx.request_repaint();
                };
                if let Some(Ok(color)) = crate::edge_wayland::within(Duration::from_secs(3), portal.color_scheme()).await { publish(color); }
                while running.load(Ordering::Relaxed) {
                    // Wake regularly to release the context when its window closes.
                    match futures_util::future::select(changes.next().boxed(), FutureExt::boxed(async_io::Timer::after(Duration::from_secs(1)))).await {
                        futures_util::future::Either::Left((Some(color), _)) => publish(color),
                        futures_util::future::Either::Left((None, _)) => break,
                        futures_util::future::Either::Right(_) => {}
                    }
                }
            });
        });
        Self { scheme, alive }
    }

    pub(super) fn apply(&self, ctx: &egui::Context, theme: crate::config::Theme) {
        apply_theme(ctx, theme, self.scheme.load(Ordering::Relaxed));
    }
}

impl Drop for ThemeWatch {
    fn drop(&mut self) { self.alive.store(false, Ordering::Relaxed); }
}

/// Keep System as System so native window decorations cannot feed a forced theme back
/// into winit's system preference. The portal only supplies egui's missing fallback.
fn apply_theme(ctx: &egui::Context, theme: crate::config::Theme, portal_scheme: u8) {
    use crate::config::Theme;
    ctx.options_mut(|options| {
        options.fallback_theme = if portal_scheme == 2 { egui::Theme::Light } else { egui::Theme::Dark };
    });
    ctx.set_theme(match theme {
        Theme::System => egui::ThemePreference::System,
        Theme::Light => egui::ThemePreference::Light,
        Theme::Dark => egui::ThemePreference::Dark,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Theme;

    #[test]
    fn system_prefers_native_then_portal_then_dark() {
        let ctx = egui::Context::default();
        for scheme in [0, 1, 2] {
            apply_theme(&ctx, Theme::System, scheme);
            assert_eq!(ctx.theme(), if scheme == 2 { egui::Theme::Light } else { egui::Theme::Dark });
            assert_eq!(ctx.options(|o| o.theme_preference), egui::ThemePreference::System);
        }
        for native in [egui::Theme::Light, egui::Theme::Dark] {
            let mut output = ctx.run_ui(egui::RawInput { system_theme: Some(native), ..Default::default() }, |_| {});
            output.textures_delta.clear();
            apply_theme(&ctx, Theme::System, if native == egui::Theme::Light { 1 } else { 2 });
            assert_eq!(ctx.theme(), native);
        }
    }

    #[test]
    fn explicit_choice_overrides_native_and_portal() {
        let ctx = egui::Context::default();
        for native in [egui::Theme::Light, egui::Theme::Dark] {
            let mut output = ctx.run_ui(egui::RawInput { system_theme: Some(native), ..Default::default() }, |_| {});
            output.textures_delta.clear();
            for scheme in [0, 1, 2] {
                apply_theme(&ctx, Theme::Light, scheme);
                assert_eq!(ctx.theme(), egui::Theme::Light);
                apply_theme(&ctx, Theme::Dark, scheme);
                assert_eq!(ctx.theme(), egui::Theme::Dark);
            }
        }
    }
}
