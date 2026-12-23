//! ROADMAP 237: inputs that send their new value. The Gallery owns each value
//! and whether each list is open.
use super::*;
use acmeui_ui::inputs::{
    SelectOption, multi_select, multi_select_option, number_input, range_slider, rating, select,
    slider, time_picker,
};
use acmeui_widgets::hit_bridge::{PointerRegion, pointer_messages};

pub(super) const CITIES: [(&str, &str); 3] = [
    ("Taipei · 臺北", "tpe"),
    ("Tainan · 臺南", "tnn"),
    ("Kaohsiung · 高雄", "khh"),
];
pub(super) const TOPPINGS: [&str; 3] = ["Pearl · 珍珠", "Pudding · 布丁", "Jelly · 仙草"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum ValueMessage {
    /// A slider's hit region; its value comes from the pointer callback.
    Track,
    CityToggle,
    City(usize),
    ToppingsToggle,
    /// One bit for each of [`TOPPINGS`].
    Toppings(u8),
    Volume(f32),
    Price(f64, f64),
    Guests(f64),
    Stars(u32),
    TimeToggle,
    Time(u32, u32),
}

fn value(message: ValueMessage) -> GalleryMessage {
    GalleryMessage::Value(message)
}

pub(super) struct ValueInputs {
    pub city: Option<usize>,
    pub city_open: bool,
    pub toppings: u8,
    pub toppings_open: bool,
    pub volume: f32,
    pub price: (f64, f64),
    pub guests: f64,
    pub stars: u32,
    pub time: (u32, u32),
    pub time_open: bool,
}

impl Default for ValueInputs {
    fn default() -> Self {
        Self {
            city: None,
            city_open: false,
            toppings: 0b001,
            toppings_open: false,
            volume: 40.0,
            price: (20.0, 70.0),
            guests: 2.0,
            stars: 3,
            time: (9, 30),
            time_open: false,
        }
    }
}

impl ValueInputs {
    /// Apply a message; `false` when it changes nothing.
    pub(super) fn apply(&mut self, message: ValueMessage) -> bool {
        fn set<T: PartialEq>(slot: &mut T, next: T) -> bool {
            let changed = *slot != next;
            *slot = next;
            changed
        }
        fn flip(open: &mut bool) -> bool {
            *open = !*open;
            true
        }
        match message {
            ValueMessage::Track => false,
            ValueMessage::CityToggle => flip(&mut self.city_open),
            ValueMessage::City(index) => {
                set(&mut self.city, Some(index)) | set(&mut self.city_open, false)
            }
            ValueMessage::ToppingsToggle => flip(&mut self.toppings_open),
            ValueMessage::Toppings(bits) => set(&mut self.toppings, bits),
            ValueMessage::Volume(v) => set(&mut self.volume, v),
            ValueMessage::Price(low, high) => set(&mut self.price, (low, high)),
            ValueMessage::Guests(n) => set(&mut self.guests, n),
            ValueMessage::Stars(n) => set(&mut self.stars, n),
            ValueMessage::TimeToggle => flip(&mut self.time_open),
            ValueMessage::Time(h, m) => set(&mut self.time, (h, m)),
        }
    }
}

fn city_message(city: &str) -> GalleryMessage {
    let index = CITIES.iter().position(|(_, value)| *value == city);
    value(ValueMessage::City(index.unwrap_or(0)))
}

fn toppings_message(chosen: &[String]) -> GalleryMessage {
    let bits = (0..TOPPINGS.len()).filter(|i| chosen.iter().any(|c| *c == i.to_string()));
    value(ValueMessage::Toppings(bits.fold(0, |b, i| b | 1 << i)))
}

/// A clickable part of these inputs, for the Gallery's hit regions.
pub(super) fn part_action(widget: &WidgetNode<GalleryMessage>) -> Option<GalleryMessage> {
    match widget {
        WidgetNode::Row(c) | WidgetNode::Column(c) => {
            c.message.filter(|m| matches!(m, GalleryMessage::Value(_)))
        }
        _ => None,
    }
}

/// What a canvas's hit region sends: its message, or for a slider nothing.
pub(super) fn canvas_action(
    canvas: &acmeui_widgets::Canvas<GalleryMessage>,
) -> Option<GalleryMessage> {
    let track = canvas.pointer().map(|_| value(ValueMessage::Track));
    canvas.activate().copied().or(track)
}

/// The sliders in the page, in unscrolled page coordinates.
pub(super) fn collect_sliders(
    widget: &WidgetNode<GalleryMessage>,
    layout: &LayoutNode,
    snapshot: &acmeui_layout::LayoutSnapshot,
    out: &mut Vec<(NodeId, PointerRegion<GalleryMessage>)>,
) {
    if let WidgetNode::Canvas(canvas) = widget
        && let (Some(callback), Some(r)) = (canvas.pointer(), snapshot.get(layout.id))
    {
        let region = PointerRegion {
            bounds: Rect::new(r.x, r.y, r.width, r.height),
            callback: std::sync::Arc::clone(callback),
        };
        out.push((layout.id, region));
    }
    for (child, child_layout) in widget.children().iter().zip(&layout.children) {
        collect_sliders(child, child_layout, snapshot, out);
    }
}

impl Gallery {
    /// Send what a press or drag does to a slider. `None` when it is on none.
    pub(super) fn slider_outcomes(&mut self, outcomes: &[PointerOutcome]) -> Option<bool> {
        let messages = pointer_messages(&mut self.click_detector, outcomes, |id| {
            let (_, region) = self.sliders.iter().find(|(node, _)| *node == id)?;
            let b = region.bounds;
            Some(PointerRegion {
                bounds: Rect::new(
                    b.origin.x.get(),
                    b.origin.y.get() - self.scroll,
                    b.size.width.get(),
                    b.size.height.get(),
                ),
                callback: std::sync::Arc::clone(&region.callback),
            })
        });
        (!messages.is_empty()).then(|| {
            messages
                .into_iter()
                .fold(false, |changed, m| self.dispatch_message(m) || changed)
        })
    }

    pub(super) fn value_input_examples(&self) -> WidgetNode<GalleryMessage> {
        let v = &self.values;
        let city = CITIES.iter().fold(
            select::<GalleryMessage>("value_city")
                .placeholder("Choose a city · 選擇城市")
                .selected_index(v.city)
                .open(v.city_open)
                .on_toggle(value(ValueMessage::CityToggle))
                .on_value(city_message),
            |s, (name, code)| s.option(SelectOption::new(*name, *code)),
        );
        let chosen = |i: &usize| v.toppings & (1 << i) != 0;
        let toppings = TOPPINGS.iter().enumerate().fold(
            multi_select::<GalleryMessage>("value_toppings")
                .placeholder("Toppings · 加料")
                .selected_values(
                    (0..TOPPINGS.len())
                        .filter(chosen)
                        .map(|i| i.to_string())
                        .collect(),
                )
                .open(v.toppings_open)
                .on_toggle(value(ValueMessage::ToppingsToggle))
                .on_value(toppings_message),
            |s, (i, name)| s.option(multi_select_option(*name, i.to_string())),
        );
        column()
            .key("value_inputs")
            .gap(12.0)
            .child(label(format!(
                "City: {}",
                v.city.map_or("none", |i| CITIES[i].0)
            )))
            .child(WidgetNode::from(city))
            .child(label(format!("Toppings: {}", v.toppings.count_ones())))
            .child(WidgetNode::from(toppings))
            .child(label(format!("Volume: {}", v.volume)))
            .child(WidgetNode::from(
                slider("value_volume")
                    .value(v.volume)
                    .step(5.0)
                    .on_value(|n| value(ValueMessage::Volume(n))),
            ))
            .child(label(format!("Price: {} to {}", v.price.0, v.price.1)))
            .child(WidgetNode::from(
                range_slider("value_price")
                    .low_value(v.price.0)
                    .high_value(v.price.1)
                    .step(5.0)
                    .on_value(|low, high| value(ValueMessage::Price(low, high))),
            ))
            .child(label(format!("Guests: {}", v.guests)))
            .child(WidgetNode::from(
                number_input("value_guests")
                    .value(v.guests)
                    .min(1.0)
                    .max(8.0)
                    .on_value(|n| value(ValueMessage::Guests(n))),
            ))
            .child(label(format!("Stars: {}", v.stars)))
            .child(WidgetNode::from(
                rating("value_stars")
                    .value(v.stars)
                    .size(acmeui_ui::ControlSize::Xl)
                    .on_value(|n| value(ValueMessage::Stars(n))),
            ))
            .child(label(format!("Time: {:02}:{:02}", v.time.0, v.time.1)))
            .child(WidgetNode::from(
                time_picker("value_time")
                    .hour(v.time.0)
                    .minute(v.time.1)
                    .open(v.time_open)
                    .on_toggle(value(ValueMessage::TimeToggle))
                    .on_value(|h, m| value(ValueMessage::Time(h, m))),
            ))
            .build()
    }
}
