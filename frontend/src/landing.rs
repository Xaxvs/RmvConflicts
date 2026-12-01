use crate::{DesktopApp, Request};
use gpui_kit::{
    component::{ActiveTheme, Disableable, button::Button},
    prelude::*,
    *,
};
use rmvconflicts::auth::Account;

impl DesktopApp {
    pub(super) fn landing_page(&self, account: &Account, cx: &Context<Self>) -> Div {
        let name = account
            .display_name
            .as_deref()
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(&account.email);

        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .p_4()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(div().text_xl().child(format!("Welcome, {name}")))
            .child(
                Button::new("sign-out")
                    .label(if self.busy {
                        "Signing out…"
                    } else {
                        "Sign out"
                    })
                    .tab_stop(true)
                    .disabled(self.busy)
                    .on_click(cx.listener(|app, _, _, cx| app.start(Request::Logout, cx))),
            )
            .when_some(self.error.clone(), |page, error| {
                page.child(
                    div()
                        .id("logout-error")
                        .role(Role::Alert)
                        .text_color(cx.theme().danger)
                        .child(error),
                )
            })
    }
}
