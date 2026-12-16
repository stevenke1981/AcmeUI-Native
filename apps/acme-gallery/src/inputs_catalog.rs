//! ROADMAP 114: input components from `acmeui_ui::inputs` that had no Gallery
//! evidence. They are static previews: no state is wired, so they show each
//! component's look in a fixed state.
use super::*;
use acmeui_ui::inputs::{
    SelectOption, ToggleItem, checkbox, color_picker, color_swatch, date_range_picker, file_upload,
    form_message, icon_button, input_otp, number_input, password_input, pin_input, radio,
    radio_group, range_slider, rating, search_input, select, slider, switch, tag_input, textarea,
    time_picker, toggle_button, toggle_group,
};

/// The inputs catalog entries in display order: (name, node).
pub(super) fn inputs_catalog_entries() -> Vec<(&'static str, WidgetNode<GalleryMessage>)> {
    vec![
        (
            "checkbox",
            checkbox("catalog_checkbox_view", true)
                .label("Email me updates · 寄送更新")
                .into(),
        ),
        (
            "switch",
            switch("catalog_switch_view", true).label("Wi-Fi").into(),
        ),
        (
            "radio_group",
            radio_group()
                .selected(Some("monthly".into()))
                .child(
                    radio("catalog_radio_monthly", "monthly")
                        .label("Monthly · 月繳")
                        .selected(true),
                )
                .child(radio("catalog_radio_yearly", "yearly").label("Yearly · 年繳"))
                .into(),
        ),
        (
            "slider",
            slider("catalog_slider_view")
                .value(40.0)
                .show_value(true)
                .into(),
        ),
        (
            "range_slider",
            range_slider("catalog_range_view")
                .low_value(20.0)
                .high_value(70.0)
                .show_labels(true)
                .into(),
        ),
        (
            "rating",
            rating("catalog_rating_view").value(4).readonly(true).into(),
        ),
        (
            "select",
            select("catalog_select_view")
                .placeholder("Choose a city · 選擇城市")
                .option(SelectOption::new("Taipei", "tpe"))
                .option(SelectOption::new("Kaohsiung", "khh"))
                .selected_index(Some(0))
                .open(true)
                .into(),
        ),
        (
            "search_input",
            search_input("catalog_search_view")
                .placeholder("Search docs · 搜尋文件")
                .into(),
        ),
        (
            "number_input",
            number_input("catalog_number_view").value(3.0).into(),
        ),
        (
            "password_input",
            password_input("catalog_password_view")
                .placeholder("Password · 密碼")
                .into(),
        ),
        (
            "pin_input",
            pin_input("catalog_pin_view").length(4).value("12").into(),
        ),
        (
            "input_otp",
            input_otp(6)
                .key("catalog_otp_view")
                .values(vec!["4", "2"])
                .into(),
        ),
        (
            "tag_input",
            tag_input("catalog_tags_view")
                .tags(vec!["rust", "ui"])
                .placeholder("Add a tag · 新增標籤")
                .into(),
        ),
        (
            "textarea",
            textarea("catalog_textarea_view")
                .placeholder("Write a note · 寫下備註")
                .rows(3)
                .into(),
        ),
        (
            "time_picker",
            time_picker("catalog_time_view").hour(9).minute(30).into(),
        ),
        (
            "toggle_button",
            // ROADMAP 168: in a row, so the column does not stretch the
            // button across the page.
            row()
                .child(
                    toggle_button("catalog_toggle_view")
                        .label("Bold · 粗體")
                        .selected(true),
                )
                .build(),
        ),
        (
            "toggle_group",
            toggle_group()
                .key("catalog_toggle_group_view")
                .item(ToggleItem::new("left", "Left"))
                .item(ToggleItem::new("center", "Center"))
                .item(ToggleItem::new("right", "Right"))
                .selected(vec!["center"])
                .into(),
        ),
        (
            "icon_button",
            icon_button("catalog_icon_button_view", acmeui_ui::IconName::Search).into(),
        ),
        (
            "color_picker",
            // ROADMAP 220: open, with Ocean chosen, so the swatches show.
            color_picker("catalog_color_view")
                .swatch(color_swatch("Ocean", "#2563EB"))
                .swatch(color_swatch("Forest", "#16A34A"))
                .selected(Some("#2563EB".to_string()))
                .open(true)
                .into(),
        ),
        (
            "date_range_picker",
            date_range_picker()
                .key("catalog_dates_view")
                .start_date("2026-12-01")
                .end_date("2026-12-15")
                .into(),
        ),
        (
            "file_upload",
            file_upload("Drop files here · 拖放檔案")
                .hint("PNG or PDF, up to 10 MB")
                .build(),
        ),
        (
            "form_message",
            form_message().text("Saved · 已儲存").success().into(),
        ),
    ]
}

pub(super) fn inputs_catalog() -> WidgetNode<GalleryMessage> {
    super::foundations_catalog::catalog("inputs_catalog", inputs_catalog_entries())
}
