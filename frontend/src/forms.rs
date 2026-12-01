use gpui_kit::component::{
    ActiveTheme, Disableable as _,
    button::{Button, ButtonVariants as _},
    input::{Input, InputContentType, InputEvent, InputState},
};
use gpui_kit::{
    Context, Div, Entity, EventEmitter, FontWeight, IntoElement, Render, Role, Subscription,
    Window, div, prelude::*, px,
};

const PASSWORD_HELP: &str = "Use 8–72 characters, including a number and a special character.";

#[derive(Clone)]
pub enum AuthRequest {
    Login {
        email: String,
        password: String,
    },
    Register {
        username: String,
        email: String,
        password: String,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Login,
    Register,
}

pub struct AuthForm {
    mode: Mode,
    username: Entity<InputState>,
    email: Entity<InputState>,
    password: Entity<InputState>,
    busy: bool,
    error: Option<String>,
    _input_events: Vec<Subscription>,
}

impl EventEmitter<AuthRequest> for AuthForm {}

impl AuthForm {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let username = cx.new(|cx| InputState::new(window, cx).placeholder("Username"));
        let email = cx.new(|cx| InputState::new(window, cx).placeholder("you@example.com"));
        let password = cx.new(|cx| InputState::new(window, cx).masked(true));
        let input_events =
            [&username, &email, &password]
                .into_iter()
                .map(|input| {
                    cx.subscribe_in(input, window, |this: &mut Self, _, event, window, cx| {
                        match event {
                            InputEvent::PressEnter {
                                secondary: false,
                                shift: false,
                            } => this.submit(window, cx),
                            InputEvent::Change if this.error.take().is_some() => cx.notify(),
                            _ => {}
                        }
                    })
                })
                .collect();
        email.update(cx, |input, cx| input.focus(window, cx));
        Self {
            mode: Mode::Login,
            username,
            email,
            password,
            busy: false,
            error: None,
            _input_events: input_events,
        }
    }

    pub fn set_status(&mut self, busy: bool, error: Option<String>, cx: &mut Context<Self>) {
        self.busy = busy;
        self.error = error;
        cx.notify();
    }

    fn switch_mode(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.error = None;
        self.mode = match self.mode {
            Mode::Login => Mode::Register,
            Mode::Register => Mode::Login,
        };
        let first = if self.mode == Mode::Register {
            &self.username
        } else {
            &self.email
        };
        first.update(cx, |input, cx| input.focus(window, cx));
        cx.notify();
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let username = self.username.read(cx).value().trim().to_owned();
        let email = self.email.read(cx).value().trim().to_owned();
        let password = self.password.read(cx).value().to_string();
        let invalid = if self.mode == Mode::Register && username.is_empty() {
            Some((&self.username, "Enter a username."))
        } else if !valid_email(&email) {
            Some((&self.email, "Enter a valid email address."))
        } else if password.is_empty() {
            Some((&self.password, "Enter your password."))
        } else if self.mode == Mode::Register && !valid_new_password(&password) {
            Some((
                &self.password,
                "Choose a password that meets the requirements above.",
            ))
        } else {
            None
        };
        if let Some((input, message)) = invalid {
            self.error = Some(message.to_owned());
            input.update(cx, |input, cx| input.focus(window, cx));
            cx.notify();
            return;
        }
        self.error = None;
        self.busy = true;
        cx.emit(match self.mode {
            Mode::Login => AuthRequest::Login { email, password },
            Mode::Register => AuthRequest::Register {
                username,
                email,
                password,
            },
        });
        cx.notify();
    }
}

fn valid_email(email: &str) -> bool {
    email.split_once('@').is_some_and(|(name, domain)| {
        !name.is_empty() && !domain.is_empty() && !domain.contains('@')
    }) && !email.chars().any(char::is_whitespace)
}

fn valid_new_password(password: &str) -> bool {
    const SPECIAL: &str = r#"!@#$%^&*()_+-=[]{};':"\|,.<>/?"#;
    (8..=72).contains(&password.encode_utf16().count())
        && password.chars().any(|ch| ch.is_ascii_digit())
        && password.contains(|ch| SPECIAL.contains(ch))
        && !password.contains(['\n', '\r', '\u{85}', '\u{2028}', '\u{2029}'])
}

#[cfg(test)]
mod tests {
    use super::{valid_email, valid_new_password};

    #[test]
    fn signup_accepts_the_same_password_boundaries_as_spring() {
        assert!(valid_new_password("1234567!"));
        assert!(valid_new_password(&format!("{}1!", "🚀".repeat(35))));
        assert!(!valid_new_password(&format!("{}a1!", "🚀".repeat(35))));
        assert!(!valid_new_password("abcd１２３!"));
        assert!(!valid_new_password("abcdef1\n!"));
        assert!(!valid_new_password("abcdefg1"));
    }

    #[test]
    fn email_validation_accepts_aliases_and_rejects_ambiguous_addresses() {
        assert!(valid_email("artist+assets@example.org"));
        for email in [
            "",
            "@example.org",
            "artist@",
            "a@b@c.org",
            "a b@example.org",
        ] {
            assert!(!valid_email(email));
        }
    }
}

fn field(label: &'static str, input: Input) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(div().text_sm().child(label))
        .child(input.aria_label(label))
}

impl Render for AuthForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let registering = self.mode == Mode::Register;
        let submit_label = match (self.mode, self.busy) {
            (Mode::Login, false) => "Sign in",
            (Mode::Login, true) => "Signing in…",
            (Mode::Register, false) => "Create account",
            (Mode::Register, true) => "Creating account…",
        };
        let fields = div()
            .w_full()
            .max_w(px(320.0))
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(if registering {
                        "Create account"
                    } else {
                        "Sign in"
                    }),
            )
            .when(registering, |form| {
                form.child(field(
                    "Username",
                    Input::new(&self.username)
                        .content_type(InputContentType::Username)
                        .disabled(self.busy),
                ))
            })
            .child(field(
                "Email",
                Input::new(&self.email)
                    .content_type(InputContentType::EmailAddress)
                    .disabled(self.busy),
            ))
            .child(field(
                "Password",
                Input::new(&self.password)
                    .content_type(if registering {
                        InputContentType::NewPassword
                    } else {
                        InputContentType::Password
                    })
                    .mask_toggle()
                    .disabled(self.busy),
            ))
            .when(registering, |form| {
                form.child(
                    div()
                        .text_sm()
                        .text_color(cx.theme().muted_foreground)
                        .child(PASSWORD_HELP),
                )
            })
            .when_some(self.error.clone(), |form, error| {
                form.child(
                    div()
                        .id("account-form-error")
                        .role(Role::Alert)
                        .text_sm()
                        .text_color(cx.theme().danger)
                        .child(error),
                )
            })
            .child(
                Button::new("submit-account")
                    .primary()
                    .tab_stop(true)
                    .disabled(self.busy)
                    .label(submit_label)
                    .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx))),
            )
            .child(
                Button::new("switch-account-mode")
                    .ghost()
                    .tab_stop(true)
                    .disabled(self.busy)
                    .label(if registering {
                        "Back to sign in"
                    } else {
                        "Create account"
                    })
                    .on_click(cx.listener(|this, _, window, cx| this.switch_mode(window, cx))),
            );

        div()
            .id("auth-scroll")
            .size_full()
            .overflow_y_scroll()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(
                div()
                    .w_full()
                    .min_h_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .p_4()
                    .child(fields),
            )
    }
}
