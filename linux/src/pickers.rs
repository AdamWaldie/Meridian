//! Two popovers: the project icon picker and the theme editor. Both apply every change at once and
//! stay open over it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use gtk4 as gtk;
use meridian_core::{Project, ThemeMode};

use crate::icons;
use crate::l10n::{self, tr};
use crate::ui::{self, Glyph, Rgb};

/// A popover beside `anchor`. Its parent is the window's content, not the anchor: the page under it
/// is rebuilt after each change, and the popover has to outlive that.
fn popover(anchor: &impl IsA<gtk::Widget>, side: gtk::PositionType, child: &impl IsA<gtk::Widget>) -> gtk::Popover {
    let pop = gtk::Popover::new();
    pop.set_child(Some(child));
    // GTK mirrors the layout, but not the side a popover opens on.
    pop.set_position(match side {
        gtk::PositionType::Right if l10n::is_right_to_left() => gtk::PositionType::Left,
        side => side,
    });
    let content = anchor.root().and_downcast::<gtk::Window>().and_then(|window| window.child());
    if let Some(content) = content
        && let Some(bounds) = anchor.compute_bounds(&content)
    {
        pop.set_parent(&content);
        let (x, y, w, h) = (bounds.x() as i32, bounds.y() as i32, bounds.width() as i32, bounds.height() as i32);
        pop.set_pointing_to(Some(&gdk::Rectangle::new(x, y, w.max(1), h.max(1))));
    }
    pop.connect_closed(|pop| {
        let pop = pop.clone();
        glib::idle_add_local_once(move || pop.unparent());
    });
    pop
}

// ---- icon picker ----

/// Shows other items in a grid.
type Show = Rc<dyn Fn(&[&str])>;

struct Emoji {
    text: String,
    /// The name and keywords, lowercased, for search.
    words: String,
    /// The place of its category in `categories`.
    category: usize,
}

/// The category bar: name, icon, and the groups of GTK's emoji data in it.
fn categories() -> [(&'static str, &'static str, &'static [u32]); 8] {
    [
        (tr!("Smileys & People"), "face.smiling", &[0, 1]),
        (tr!("Animals & Nature"), "sun.max.fill", &[3]),
        (tr!("Food & Drink"), "cup.and.saucer.fill", &[4]),
        (tr!("Activity"), "medal", &[6]),
        (tr!("Travel & Places"), "car.fill", &[5]),
        (tr!("Objects"), "gift.fill", &[7]),
        (tr!("Symbols"), "heart.fill", &[8]),
        (tr!("Flags"), "flag.fill", &[9]),
    ]
}

/// Every emoji, category after category, from the data GTK carries for its own emoji chooser: no
/// table of ours to keep up with Unicode. Empty if a later GTK changes the data's shape.
fn emoji_catalog() -> Vec<Emoji> {
    let Ok(bytes) = gio::resources_lookup_data("/org/gtk/libgtk/emoji/en.data", gio::ResourceLookupFlags::NONE) else {
        return Vec::new();
    };
    let Ok(shape) = glib::VariantType::new("a(aussasu)") else { return Vec::new() };
    let data = glib::Variant::from_bytes_with_type(&bytes, &shape);
    if !data.is_normal_form() {
        return Vec::new();
    }
    let categories = categories();
    let mut all: Vec<Emoji> = data
        .iter()
        .filter_map(|entry| {
            let codes: Vec<u32> = entry.child_value(0).get()?;
            let name: String = entry.child_value(1).get()?;
            let keywords: Vec<String> = entry.child_value(3).get()?;
            let group: u32 = entry.child_value(4).get()?;
            let category = categories.iter().position(|(_, _, groups)| groups.contains(&group))?;
            // A zero marks where a skin tone would go; without it the emoji is the plain one.
            let text: String =
                codes.iter().filter(|code| **code != 0).filter_map(|code| char::from_u32(*code)).collect();
            Some(Emoji { text, words: format!("{name} {}", keywords.join(" ")).to_lowercase(), category })
        })
        .collect();
    all.sort_by_key(|emoji| emoji.category);
    all
}

/// A grid of picks, eight a row; only the rows in view have widgets. Returns it with a function
/// that shows other items. A click on a cell runs `pick`.
fn grid(cell: fn(&str) -> gtk::Widget, current: Rc<RefCell<String>>, pick: Rc<dyn Fn(&str)>) -> (gtk::GridView, Show) {
    let selection = gtk::SingleSelection::new(None::<gtk::StringList>);
    selection.set_autoselect(false);
    selection.set_can_unselect(true);
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_bind(move |_, item| {
        let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
        let text = item.item().and_downcast::<gtk::StringObject>().map(|s| s.string()).unwrap_or_default();
        item.set_child(Some(&cell(&text)));
    });
    let view = gtk::GridView::new(Some(selection.clone()), Some(factory));
    view.set_min_columns(8);
    view.set_max_columns(8);
    view.add_css_class("meridian-grid");

    // Showing other items moves the selection too; only a click is a pick.
    let quiet = Rc::new(Cell::new(false));
    let silenced = quiet.clone();
    selection.connect_selected_item_notify(move |selection| {
        if silenced.get() {
            return;
        }
        if let Some(picked) = selection.selected_item().and_downcast::<gtk::StringObject>() {
            pick(&picked.string());
        }
    });
    let show: Show = Rc::new(move |items: &[&str]| {
        quiet.set(true);
        selection.set_model(Some(&gtk::StringList::new(items)));
        let at = items.iter().position(|item| *item == current.borrow().as_str());
        selection.set_selected(at.map(|at| at as u32).unwrap_or(gtk::INVALID_LIST_POSITION));
        quiet.set(false);
    });
    (view, show)
}

fn scrolled(child: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).child(child).build()
}

/// A project's icon, picked like a space icon in Arc: Emoji or Icon, and a trash button that clears
/// it. `pick` gets an emoji, an SF Symbol name, or nothing.
pub fn icon_picker(anchor: &impl IsA<gtk::Widget>, side: gtk::PositionType, icon: &str, pick: impl Fn(&str) + 'static) {
    let current = Rc::new(RefCell::new(icon.to_string()));
    let (held, pick) = (current.clone(), Rc::new(pick));
    let pick: Rc<dyn Fn(&str)> = Rc::new(move |icon: &str| {
        if *held.borrow() != icon {
            held.replace(icon.to_string());
            pick(icon);
        }
    });

    let body = ui::vbox(10);
    body.set_size_request(280, 330);
    body.set_margin_top(6);
    body.set_margin_bottom(6);
    body.set_margin_start(6);
    body.set_margin_end(6);

    let emoji = emoji_catalog();
    let (emoji_view, show_emoji) = grid(
        |text| {
            let label = gtk::Label::new(Some(text));
            label.add_css_class("meridian-emoji");
            label.upcast()
        },
        current.clone(),
        pick.clone(),
    );
    let all: Rc<Vec<Emoji>> = Rc::new(emoji);
    let texts: Vec<&str> = all.iter().map(|e| e.text.as_str()).collect();
    show_emoji(&texts);
    let (symbol_view, show_symbols) =
        grid(|name| ui::glyph(Glyph::Symbol(ui::symbol(name)), 20).upcast(), current.clone(), pick.clone());
    let names: Vec<&str> = icons::SYMBOLS[..icons::PICKER].iter().map(|(name, _)| *name).collect();
    show_symbols(&names);

    // Emoji: search, the grid, and the categories, which jump to their first emoji.
    let emoji_tab = ui::vbox(8);
    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some(tr!("Search")));
    search.add_css_class("meridian-search");
    emoji_tab.append(&search);
    let emoji_scroll = scrolled(&emoji_view);
    emoji_tab.append(&emoji_scroll);
    emoji_tab.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    let (catalog, show) = (all.clone(), show_emoji.clone());
    search.connect_search_changed(move |search| {
        let query = search.text().to_lowercase();
        let words: Vec<&str> = query.split_whitespace().collect();
        let found: Vec<&str> =
            catalog.iter().filter(|e| words.iter().all(|w| e.words.contains(w))).map(|e| e.text.as_str()).collect();
        show(&found);
    });
    let jumps = ui::hbox(0);
    jumps.set_homogeneous(true);
    for (index, (name, symbol, _)) in categories().iter().enumerate() {
        let (catalog, search, scroll) = (all.clone(), search.clone(), emoji_scroll.clone());
        let jump = ui::button(&ui::glyph(Glyph::Symbol(ui::symbol(symbol)), 16), "bare dim", name, move || {
            search.set_text("");
            let first = catalog.iter().position(|e| e.category == index).unwrap_or(0);
            let (row, rows) = ((first / 8) as f64, catalog.len().div_ceil(8).max(1) as f64);
            // After the grid has every emoji again and has measured itself.
            let scroll = scroll.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(200), move || {
                let adjustment = scroll.vadjustment();
                adjustment.set_value(adjustment.upper() * row / rows);
            });
        });
        jumps.append(&jump);
    }
    emoji_tab.append(&jumps);

    let stack = gtk::Stack::new();
    stack.add_named(&emoji_tab, Some("emoji"));
    stack.add_named(&scrolled(&symbol_view), Some("icon"));
    stack.set_vexpand(true);

    // Emoji and Icon on a capsule, the chosen one on the accent; the trash beside them.
    let head = ui::hbox(8);
    head.set_halign(gtk::Align::Center);
    let tabs = ui::hbox(0);
    tabs.add_css_class("meridian-tabs");
    tabs.set_homogeneous(true);
    tabs.set_size_request(150, -1);
    let buttons: Vec<gtk::Button> = ["Emoji", tr!("Icon")].iter().map(|title| gtk::Button::with_label(title)).collect();
    let choose = {
        let (stack, buttons) = (stack.clone(), buttons.clone());
        Rc::new(move |tab: usize| {
            stack.set_visible_child_name(["emoji", "icon"][tab]);
            for (index, button) in buttons.iter().enumerate() {
                if index == tab { button.add_css_class("meridian-on") } else { button.remove_css_class("meridian-on") }
            }
        })
    };
    for (index, button) in buttons.iter().enumerate() {
        let choose = choose.clone();
        button.connect_clicked(move |_| choose(index));
        tabs.append(button);
    }
    head.append(&tabs);
    let (clear, emoji_shown, symbols_shown, catalog) = (pick.clone(), show_emoji, show_symbols, all.clone());
    head.append(&ui::button(
        &ui::glyph(Glyph::Symbol(ui::symbol("trash")), 14),
        "bare round",
        tr!("Remove the icon"),
        move || {
            clear("");
            // Shown again so neither grid keeps a highlight.
            emoji_shown(&catalog.iter().map(|e| e.text.as_str()).collect::<Vec<_>>());
            symbols_shown(&icons::SYMBOLS[..icons::PICKER].iter().map(|(name, _)| *name).collect::<Vec<_>>());
        },
    ));
    body.append(&head);
    body.append(&stack);
    choose(if ui::is_emoji(icon) { 0 } else { 1 });
    popover(anchor, side, &body).popup();
}

// ---- theme editor ----

/// Gives the project one of the named colors: a color set, a blend, or grain from elsewhere goes.
fn pick_color(project: &mut Project, token: &str) {
    project.color = token.into();
    project.theme_colors.clear();
    project.theme_grain = 0;
    if project.theme_intensity == 0 {
        project.theme_intensity = 50;
    }
}

/// The color the editor marks: none for a theme that is off, or whose colors have no name.
fn picked(project: &Project) -> Option<&str> {
    (project.theme_intensity > 0 && project.theme_colors.is_empty()).then_some(project.color.as_str())
}

/// A color's square; `None` is the empty one that turns the theme off.
fn swatch(token: Option<&'static str>) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::new();
    area.set_content_width(24);
    area.set_content_height(24);
    area.set_draw_func(move |area, cr, _, _| {
        ui::rrect(cr, 0.5, 0.5, 23.0, 23.0, 2.5);
        if let Some(token) = token {
            let color = Rgb::token(token);
            cr.set_source_rgb(color.0, color.1, color.2);
            let _ = cr.fill();
            return;
        }
        let fg = area.color();
        cr.set_source_rgba(fg.red() as f64, fg.green() as f64, fg.blue() as f64, 0.5);
        cr.set_line_width(1.0);
        let _ = cr.stroke();
        cr.move_to(4.0, 20.0);
        cr.line_to(20.0, 4.0);
        let _ = cr.stroke();
    });
    area
}

/// The theme editor beside `anchor`: a light or dark sidebar, one of the named colors, and how strong
/// it is. `changed` runs on every change, for a live preview, and `closed` once: with the result, or
/// with nothing when nothing was changed.
pub fn theme_editor(
    anchor: &impl IsA<gtk::Widget>,
    side: gtk::PositionType,
    project: Project,
    changed: impl Fn(&Project) + 'static,
    closed: impl Fn(Option<&Project>) + 'static,
) {
    let opened = project.clone();
    let draft = Rc::new(RefCell::new(project));
    let body = ui::vbox(12);
    body.set_margin_top(6);
    body.set_margin_bottom(6);
    body.set_margin_start(6);
    body.set_margin_end(6);

    let strength = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 100.0, 5.0);
    let tip = tr!("How strong the theme is: faint on the left, solid on the right");
    strength.set_tooltip_text(Some(tip));
    strength.update_property(&[gtk::accessible::Property::Label(tip)]);
    strength.set_value(draft.borrow().theme_intensity as f64);

    let mut modes: Vec<(ThemeMode, gtk::Button)> = Vec::new();
    let mut colors: Vec<(Option<&'static str>, gtk::Button)> = Vec::new();
    // Marks what is picked and shows it in the window. The buttons it marks call it, so it is filled
    // in once they exist.
    let update: Rc<RefCell<Box<dyn Fn()>>> = Rc::new(RefCell::new(Box::new(|| {})));

    let tabs = ui::hbox(0);
    tabs.add_css_class("meridian-tabs");
    tabs.set_homogeneous(true);
    for (mode, name, tip) in [
        (ThemeMode::Auto, tr!("System"), tr!("Follow the system")),
        (ThemeMode::Light, tr!("Light"), tr!("Light sidebar")),
        (ThemeMode::Dark, tr!("Dark"), tr!("Dark sidebar")),
    ] {
        let (d, update) = (draft.clone(), update.clone());
        let button = ui::button(&gtk::Label::new(Some(name)), "", tip, move || {
            d.borrow_mut().theme_mode = mode;
            update.borrow()();
        });
        tabs.append(&button);
        modes.push((mode, button));
    }
    body.append(&tabs);

    let grid = gtk::Grid::new();
    grid.set_row_spacing(2);
    grid.set_column_spacing(2);
    for (at, token) in std::iter::once(None).chain(ui::TOKENS.map(Some)).enumerate() {
        let (d, update, scale) = (draft.clone(), update.clone(), strength.clone());
        let tip = token.map_or(tr!("No color"), ui::color_title);
        let button = ui::button(&swatch(token), "bare swatch", tip, move || {
            match token {
                Some(token) => pick_color(&mut d.borrow_mut(), token),
                None => d.borrow_mut().theme_intensity = 0,
            }
            let strength = d.borrow().theme_intensity;
            scale.set_value(strength as f64);
            update.borrow()();
        });
        grid.attach(&button, at as i32 % 6, at as i32 / 6, 1, 1);
        colors.push((token, button));
    }
    body.append(&grid);
    body.append(&strength);

    let (d, run) = (draft.clone(), update.clone());
    strength.connect_value_changed(move |scale| {
        let value = scale.value().round() as i64;
        if d.borrow().theme_intensity != value {
            d.borrow_mut().theme_intensity = value;
            run.borrow()();
        }
    });

    let d = draft.clone();
    *update.borrow_mut() = Box::new(move || {
        let project = d.borrow().clone();
        for (mode, button) in &modes {
            mark(button, *mode == project.theme_mode);
        }
        for (token, button) in &colors {
            mark(button, if token.is_none() { project.theme_intensity == 0 } else { picked(&project) == *token });
        }
        changed(&project);
    });
    update.borrow()();

    let pop = popover(anchor, side, &body);
    pop.connect_closed(move |_| {
        // The update holds the buttons and they hold it: let go, or the editor stays in memory.
        *update.borrow_mut() = Box::new(|| {});
        let project = draft.borrow().clone();
        closed(Some(&project).filter(|project| **project != opened));
    });
    pop.popup();
}

fn mark(button: &gtk::Button, on: bool) {
    if on { button.add_css_class("meridian-on") } else { button.remove_css_class("meridian-on") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picking_a_color_replaces_a_blend_and_turns_the_theme_on() {
        let mut project = Project {
            id: String::new(),
            name: String::new(),
            notes: String::new(),
            archived: false,
            sort_order: 0,
            created_at: 0,
            key: String::new(),
            icon: String::new(),
            color: "blue".into(),
            theme_colors: vec!["#E5484D".into(), "#F76B15".into()],
            theme_mode: ThemeMode::Dark,
            theme_intensity: 0,
            theme_grain: 40,
        };
        assert_eq!(picked(&project), None);
        project.theme_intensity = 80;
        assert_eq!(picked(&project), None, "a blend has no name");
        project.theme_intensity = 0;
        pick_color(&mut project, "teal");
        assert_eq!(picked(&project), Some("teal"));
        assert_eq!((project.theme_intensity, project.theme_grain), (50, 0));
        project.theme_intensity = 80;
        pick_color(&mut project, "red");
        assert_eq!((project.theme_intensity, project.theme_mode), (80, ThemeMode::Dark));
    }
}
