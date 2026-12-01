#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod forms;
mod landing;

use forms::{AuthForm, AuthRequest};
use gpui_kit::{
    component::{ActiveTheme, Theme, ThemeMode},
    prelude::*,
    *,
};
use rmvconflicts::auth::{Account, Client};

enum Request {
    Restore,
    Form(AuthRequest),
    Logout,
}

impl Request {
    fn run(self) -> Result<Option<Account>, String> {
        let client = Client::new()?;
        match self {
            Self::Restore => client.current_account(),
            Self::Logout => client.logout().map(|()| None),
            Self::Form(AuthRequest::Login { email, password }) => {
                client.login_account(&email, &password).map(Some)
            }
            Self::Form(AuthRequest::Register {
                username,
                email,
                password,
            }) => client
                .register_account(&username, &email, &password)
                .map(Some),
        }
    }
}

enum Screen {
    Restoring,
    SignedOut,
    Form(Entity<AuthForm>),
    Landing(Account),
}

struct DesktopApp {
    screen: Screen,
    subscription: Option<Subscription>,
    busy: bool,
    error: Option<String>,
}

impl DesktopApp {
    fn new(cx: &mut Context<Self>) -> Self {
        let mut app = Self {
            screen: Screen::Restoring,
            subscription: None,
            busy: false,
            error: None,
        };
        app.start(Request::Restore, cx);
        app
    }

    fn start(&mut self, request: Request, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.error = None;
        self.refresh_status(cx);
        // The existing API client uses blocking HTTP and Windows Credential
        // Manager. Keep both off the event loop, even during session restore.
        let work = cx.background_spawn(async move { request.run() });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |app, cx| app.finish(result, cx));
        })
        .detach();
    }

    fn finish(&mut self, result: Result<Option<Account>, String>, cx: &mut Context<Self>) {
        self.busy = false;
        match result {
            Ok(Some(account)) => {
                self.subscription = None;
                self.screen = Screen::Landing(account);
            }
            Ok(None) => {
                self.subscription = None;
                self.screen = Screen::SignedOut;
            }
            Err(error) => {
                if matches!(self.screen, Screen::Restoring) {
                    self.screen = Screen::SignedOut;
                }
                self.error = Some(error);
            }
        }
        self.refresh_status(cx);
    }

    fn refresh_status(&self, cx: &mut Context<Self>) {
        if let Screen::Form(view) = &self.screen {
            view.update(cx, |form, cx| {
                form.set_status(self.busy, self.error.clone(), cx)
            });
        }
        cx.notify();
    }
}

impl Render for DesktopApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if matches!(self.screen, Screen::SignedOut) {
            let form = cx.new(|cx| AuthForm::new(window, cx));
            form.update(cx, |form, cx| {
                form.set_status(self.busy, self.error.clone(), cx)
            });
            self.subscription = Some(cx.subscribe(&form, |app, _, request, cx| {
                app.start(Request::Form(request.clone()), cx)
            }));
            self.screen = Screen::Form(form);
        }
        match &self.screen {
            Screen::Form(view) => view.clone().into_any_element(),
            Screen::Landing(account) => self.landing_page(account, cx).into_any_element(),
            _ => div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .bg(cx.theme().background)
                .text_color(cx.theme().foreground)
                .child("Restoring your session…")
                .into_any_element(),
        }
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        Theme::change(ThemeMode::Dark, None, cx);
        cx.set_app_identity("dev.xaxvs.rmvconflicts", "RmvConflicts");
        let bounds = Bounds::centered(None, size(px(1152.), px(760.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("RmvConflicts".into()),
                ..Default::default()
            }),
            window_min_size: Some(size(px(360.), px(360.))),
            app_id: Some("dev.xaxvs.rmvconflicts".into()),
            ..Default::default()
        };
        open_window(options, cx, |_, cx| cx.new(DesktopApp::new))
            .expect("RmvConflicts could not open its desktop window");
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}
