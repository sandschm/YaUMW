//! Window that shows the sign-in page of a provider.

use std::rc::Rc;

use anyhow::Context;
use tempfile::TempDir;
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::platform::windows::IconExtWindows;
use winit::window::{Icon, Window, WindowId};
use wry::http::Request;
use wry::{WebContext, WebView, WebViewBuilder};
use yaumw_core::account::Service;
use yaumw_core::secrets::Secret;
use yaumw_core::tr;

pub const SUBCOMMAND: &str = "sign-in-window";

/// The number that `build.rs` gives to the icon of the program.
const ICON_RESOURCE: u16 = 1;
const SIZE: LogicalSize<f64> = LogicalSize::new(520.0, 760.0);
/// Epic shows the code as a page of plain JSON. Every other page only leads to
/// a message that is ignored.
const REPORT_TEXT: &str = r#"
    addEventListener("DOMContentLoaded", () => {
        if (location.pathname === "/id/api/redirect" && document.body) {
            const source = document.querySelector("pre") || document.body;
            window.ipc.postMessage(source.textContent);
        }
    });
"#;

/// Shows the sign-in page and prints the one-time code to standard output.
pub fn run(service: &str) -> anyhow::Result<()> {
    let service = Service::ALL
        .into_iter()
        .find(|known| known.name() == service)
        .with_context(|| format!("unknown service {service}"))?;
    let event_loop = EventLoop::<Secret>::with_user_event().build()?;
    event_loop.set_control_flow(ControlFlow::Wait);
    // Otherwise the browser would create a folder next to the program.
    let data = TempDir::new()?;
    let mut window = LoginWindow {
        service,
        login_url: service.login_url()?,
        proxy: event_loop.create_proxy(),
        browser: WebContext::new(Some(data.path().to_owned())),
        view: None,
        outcome: None,
    };
    event_loop.run_app(&mut window)?;
    let code = window.outcome.take().with_context(|| {
        tr!(
            "The window was closed without signing in",
            "Das Fenster wurde ohne Anmeldung geschlossen"
        )
    })??;
    println!("{}", code.expose());
    Ok(())
}

struct LoginWindow {
    service: Service,
    login_url: String,
    proxy: EventLoopProxy<Secret>,
    browser: WebContext,
    // The web view has to be dropped before its window.
    view: Option<(WebView, Window)>,
    outcome: Option<anyhow::Result<Secret>>,
}

impl LoginWindow {
    fn open(&mut self, event_loop: &ActiveEventLoop) -> anyhow::Result<(WebView, Window)> {
        let attributes = Window::default_attributes()
            .with_title(tr!("Sign in to {}", "Bei {} anmelden", self.service))
            .with_inner_size(SIZE)
            .with_window_icon(Icon::from_resource(ICON_RESOURCE, None).ok());
        let window = event_loop.create_window(attributes)?;
        let service = self.service;
        let proxy = self.proxy.clone();
        // Returns whether the page was the last one of a sign-in.
        let inspect = Rc::new(move |address: &str, text: &str| {
            let code = service.authorization_code(address, text);
            // Fails only if the window is already closing.
            code.is_some_and(|code| proxy.send_event(code).is_ok())
        });
        let on_navigation = inspect.clone();
        let view = WebViewBuilder::new_with_web_context(&mut self.browser)
            .with_url(&self.login_url)
            // Neither cookies nor form data stay on disk.
            .with_incognito(true)
            .with_navigation_handler(move |address| !on_navigation(&address, ""))
            .with_initialization_script(REPORT_TEXT)
            .with_ipc_handler(move |message: Request<String>| {
                inspect(&message.uri().to_string(), message.body());
            })
            .build(&window)?;
        window.focus_window();
        Ok((view, window))
    }
}

impl ApplicationHandler<Secret> for LoginWindow {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.view.is_some() {
            return;
        }
        match self.open(event_loop) {
            Ok(view) => self.view = Some(view),
            Err(error) => {
                self.outcome = Some(Err(error));
                event_loop.exit();
            }
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, code: Secret) {
        self.outcome = Some(Ok(code));
        event_loop.exit();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if event == WindowEvent::CloseRequested {
            event_loop.exit();
        }
    }
}
