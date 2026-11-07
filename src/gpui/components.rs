use super::*;

impl Studio {
    pub(super) fn modal_frame(&self, id: &'static str, body: impl IntoElement) -> AnyElement {
        let t = Tokens::new(self.adapter.app.settings.theme);
        div()
            .absolute()
            .inset_0()
            .bg(rgba(0x000000a0))
            .flex()
            .items_center()
            .justify_center()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .id(id)
                    .tab_stop(false)
                    .w(px(520.))
                    .max_w_full()
                    .max_h_full()
                    .p_6()
                    .bg(rgb(t.surface))
                    .border_1()
                    .border_color(rgb(t.border))
                    .rounded(px(RADIUS))
                    .child(body)
                    .focus_trap(id, &self.dialog_focus),
            )
            .into_any_element()
    }
    pub(super) fn button(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        command: Command,
        primary: bool,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> Button {
        let b = Button::new(id)
            .label(label)
            .rounded(px(RADIUS))
            .h(px(BUTTON_HEIGHT))
            .disabled(!enabled)
            .on_click(cx.listener(move |this, _, window, cx| this.command(command, window, cx)));
        if primary { b.primary() } else { b.secondary() }
    }
    pub(super) fn brand(&self, side: f32) -> Div {
        div()
            .relative()
            .size(px(side))
            .flex_none()
            .child(
                img(self.images.brand[0].clone())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Contain)
                    .opacity(0.55),
            )
            .child(
                img(self.images.brand[1].clone())
                    .absolute()
                    .left(px(side * 0.15))
                    .top(px(side * 0.15))
                    .size(px(side * 0.7))
                    .object_fit(ObjectFit::Contain),
            )
    }
    pub(super) fn tool_button(
        &self,
        id: &'static str,
        label: &'static str,
        icon: IconName,
        command: Command,
        icon_only: bool,
        cx: &mut Context<Self>,
    ) -> Button {
        let button = Button::new(id)
            .icon(icon)
            .tooltip(label)
            .accessibility_label(label)
            .rounded(px(RADIUS))
            .h(px(BUTTON_HEIGHT))
            .ghost()
            .on_click(cx.listener(move |this, _, window, cx| this.command(command, window, cx)));
        if icon_only {
            button.w(px(BUTTON_HEIGHT))
        } else {
            button.label(label)
        }
    }

    pub(super) fn workspace_button(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        action: WorkspaceAction,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> Button {
        self.button(id, label, Command::Workspace(action), selected, true, cx)
            .outline()
    }
}
