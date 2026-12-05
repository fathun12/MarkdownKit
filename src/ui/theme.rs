use iced::theme::Palette;
use iced::widget::overlay::menu;
use iced::widget::{button, container, pick_list, slider, text, text_editor};
use iced::{color, Background, Border, Color, Font, Size, Theme};

use crate::ux::state::State;

// ---------- Ukuran & spacing ----------
pub const WINDOW: Size = Size::new(1000.0, 700.0);
pub const FONT_EDITOR: Font = Font::MONOSPACE;
pub const TEXT_EDITOR: f32 = 16.0;
pub const TEXT_SMALL: f32 = 12.0;
pub const TEXT_TOOL: f32 = 13.0;
pub const SPACING_SM: f32 = 2.0;
pub const SPACING_LG: f32 = 12.0;
pub const RADIUS: f32 = 5.0;
pub const BUTTON_PAD: [f32; 2] = [3.0, 10.0];
pub const BAR_PAD: [f32; 2] = [4.0, 8.0];
pub const PANE_PAD: f32 = 24.0;
pub const PREVIEW_CHUNK: usize = 20;
pub const PREVIEW_CHUNK_ESTIMATE: f32 = 800.0;
pub const PREVIEW_OVERSCAN: f32 = 1000.0;
pub const PREVIEW_GAP: f32 = 14.0;
pub const SCROLL_WIDTH: f32 = 10.0;
pub const SCROLL_THUMB: u16 = 32;
pub const ICON_SIZE: f32 = 16.0;
pub const ICON_SHEET: f32 = 11.0;
pub const ICON_LINE: f32 = 1.5;
pub const ICON_PAD: f32 = 6.0;
pub const TIP_PAD: [f32; 2] = [4.0, 8.0];
pub const TIP_GAP: f32 = 6.0;

// ---------- Warna ----------
fn light() -> Palette {
    Palette {
        background: color!(0xFAFAF8),
        text: color!(0x2B2B2B),
        primary: color!(0x3B6EA5),
        success: color!(0x4C8C5A),
        warning: color!(0xB7893A),
        danger: color!(0xB5483F),
    }
}

fn dark() -> Palette {
    Palette {
        background: color!(0x1E1F22),
        text: color!(0xD8D8D8),
        primary: color!(0x7AA2D6),
        success: color!(0x7FB88A),
        warning: color!(0xD6B26A),
        danger: color!(0xD9776E),
    }
}

pub fn theme(state: &State) -> Theme {
    if state.dark {
        Theme::custom("MarkdownKit Dark".to_string(), dark())
    } else {
        Theme::custom("MarkdownKit Light".to_string(), light())
    }
}

// ---------- Container ----------
pub fn bar(theme: &Theme) -> container::Style {
    let p = theme.palette();
    container::Style {
        background: Some(Background::Color(mix(p.background, p.text, 0.04))),
        ..container::Style::default()
    }
}

pub fn pane(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(theme.extended_palette().background.base.color)),
        ..container::Style::default()
    }
}

pub fn pane_alt(theme: &Theme) -> container::Style {
    bar(theme)
}

// ---------- Teks ----------
pub fn muted(theme: &Theme) -> text::Style {
    let p = theme.extended_palette();
    text::Style {
        color: Some(mix(p.background.base.text, p.background.weak.color, 0.3)),
    }
}

// ---------- Tombol ----------
fn mix(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

/// Normal transparan, hover samar, ditekan lebih pekat, nonaktif redup.
pub fn tool_button(theme: &Theme, status: button::Status) -> button::Style {
    let p = theme.extended_palette();
    let bar = p.background.weak.color;
    let strong = p.background.strong.color;
    let text = p.background.base.text;

    let (background, text_color) = match status {
        button::Status::Active => (None, text),
        button::Status::Hovered => (Some(mix(bar, strong, 0.45)), text),
        button::Status::Pressed => (Some(mix(bar, strong, 0.9)), text),
        button::Status::Disabled => (None, mix(text, bar, 0.6)),
    };

    button::Style {
        background: background.map(Background::Color),
        text_color,
        border: Border::default().rounded(RADIUS),
        ..button::Style::default()
    }
}

/// Tab mode: yang aktif tampil sebagai pil terangkat dengan garis tipis.
pub fn tab_button(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let style = tool_button(theme, status);
        if !active {
            return style;
        }
        let p = theme.extended_palette();
        button::Style {
            background: Some(Background::Color(p.background.base.color)),
            text_color: p.primary.base.color,
            border: Border {
                color: mix(p.background.weak.color, p.background.strong.color, 0.6),
                width: 1.0,
                radius: RADIUS.into(),
            },
            ..style
        }
    }
}

/// Umpan balik sesaat setelah menyalin.
pub fn copied_button(theme: &Theme, _status: button::Status) -> button::Style {
    let p = theme.extended_palette();
    button::Style {
        background: Some(Background::Color(mix(
            p.background.weak.color,
            p.success.base.color,
            0.22,
        ))),
        text_color: p.success.strong.color,
        border: Border::default().rounded(RADIUS),
        ..button::Style::default()
    }
}

// ---------- Editor ----------
pub fn editor(theme: &Theme, status: text_editor::Status) -> text_editor::Style {
    text_editor::Style {
        background: Background::Color(iced::Color::TRANSPARENT),
        border: Border::default(),
        ..text_editor::default(theme, status)
    }
}

// ---------- Dropdown ----------
pub fn dropdown(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let p = theme.extended_palette();
    let background = match status {
        pick_list::Status::Active => Color::TRANSPARENT,
        _ => mix(p.background.weak.color, p.background.strong.color, 0.45),
    };

    pick_list::Style {
        background: Background::Color(background),
        text_color: p.background.base.text,
        handle_color: p.background.base.text,
        border: Border::default().rounded(RADIUS),
        ..pick_list::default(theme, status)
    }
}

pub fn dropdown_menu(theme: &Theme) -> menu::Style {
    let p = theme.extended_palette();
    menu::Style {
        background: Background::Color(p.background.base.color),
        border: Border {
            color: p.background.strong.color,
            width: 1.0,
            radius: RADIUS.into(),
        },
        ..menu::default(theme)
    }
}

// ---------- Scrollbar editor ----------
pub fn scrollbar(theme: &Theme, status: slider::Status) -> slider::Style {
    let p = theme.extended_palette();
    let track = Background::Color(p.background.weak.color);
    let strength = if status == slider::Status::Active { 0.5 } else { 0.9 };

    slider::Style {
        rail: slider::Rail {
            backgrounds: (track, track),
            width: SCROLL_WIDTH,
            border: Border::default(),
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Rectangle {
                width: SCROLL_THUMB,
                border_radius: RADIUS.into(),
            },
            background: Background::Color(mix(
                p.background.weak.color,
                p.background.strong.color,
                strength,
            )),
            border_width: 0.0,
            border_color: Color::TRANSPARENT,
        },
    }
}

// ---------- Ikon salin ----------
pub fn icon_line(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(theme.extended_palette().background.base.text)),
        border: Border::default().rounded(1.0),
        ..container::Style::default()
    }
}

pub fn icon_sheet(theme: &Theme) -> container::Style {
    container::Style {
        border: Border {
            color: theme.extended_palette().background.base.text,
            width: ICON_LINE,
            radius: 2.5.into(),
        },
        ..container::Style::default()
    }
}

// ---------- Tooltip & teks status ----------
pub fn tooltip(theme: &Theme) -> container::Style {
    let p = theme.extended_palette();
    container::Style {
        background: Some(Background::Color(p.background.base.color)),
        text_color: Some(p.background.base.text),
        border: Border {
            color: p.background.strong.color,
            width: 1.0,
            radius: RADIUS.into(),
        },
        ..container::Style::default()
    }
}

pub fn success(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(theme.extended_palette().success.strong.color),
    }
}