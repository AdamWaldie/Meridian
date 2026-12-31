//! Three popovers: the project icon picker, the app icon, and the theme editor. Each applies every
//! change at once and stays open over it.

use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, glib};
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
    drop_when_closed(&pop);
    pop
}

fn drop_when_closed(pop: &gtk::Popover) {
    pop.connect_closed(|pop| {
        let pop = pop.clone();
        glib::idle_add_local_once(move || pop.unparent());
    });
}

/// Puts `next` where `pop` is, to open in its place.
fn place_like(next: &impl IsA<gtk::Popover>, pop: &gtk::Popover) {
    let next = next.upcast_ref::<gtk::Popover>();
    if let Some(parent) = pop.parent() {
        next.set_parent(&parent);
        next.set_pointing_to(Some(&pop.pointing_to().1));
        next.set_position(pop.position());
        drop_when_closed(next);
    }
}

// ---- icon picker ----

/// A project's icon: one of the drawn ones, an emoji from the desktop's own chooser, or none. `pick`
/// gets an SF Symbol name, an emoji, or nothing.
pub fn icon_picker(anchor: &impl IsA<gtk::Widget>, side: gtk::PositionType, icon: &str, pick: impl Fn(&str) + 'static) {
    let pick: Rc<dyn Fn(&str)> = Rc::new(pick);
    let body = ui::vbox(10);
    body.set_size_request(280, 330);
    body.set_margin_top(6);
    body.set_margin_bottom(6);
    body.set_margin_start(6);
    body.set_margin_end(6);

    // A grid of eight a row; only the rows in view have widgets.
    let names: Vec<&str> = icons::SYMBOLS[..icons::PICKER].iter().map(|(name, _)| *name).collect();
    let selection = gtk::SingleSelection::new(Some(gtk::StringList::new(&names)));
    selection.set_autoselect(false);
    selection.set_can_unselect(true);
    // By drawing, since older icons are stored without the grid's `.fill`.
    let drawn = !icon.is_empty() && !ui::is_emoji(icon);
    let at = names.iter().position(|name| drawn && ui::symbol(name) == ui::symbol(icon));
    selection.set_selected(at.map_or(gtk::INVALID_LIST_POSITION, |at| at as u32));
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_bind(|_, item| {
        let Some(item) = item.downcast_ref::<gtk::ListItem>() else { return };
        let name = item.item().and_downcast::<gtk::StringObject>().map(|s| s.string()).unwrap_or_default();
        item.set_child(Some(&ui::glyph(Glyph::Symbol(ui::symbol(&name)), 20)));
    });
    let view = gtk::GridView::new(Some(selection.clone()), Some(factory));
    view.set_min_columns(8);
    view.set_max_columns(8);
    view.add_css_class("meridian-grid");
    let picked = pick.clone();
    selection.connect_selected_item_notify(move |selection| {
        if let Some(name) = selection.selected_item().and_downcast::<gtk::StringObject>() {
            picked(&name.string());
        }
    });
    body.append(
        &gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).vexpand(true).child(&view).build(),
    );

    let foot = ui::hbox(8);
    let pop = popover(anchor, side, &body);
    let (weak, picked) = (pop.downgrade(), pick.clone());
    foot.append(&ui::text_button("Emoji…", "pill", move || {
        let Some(pop) = weak.upgrade() else { return };
        let chooser = gtk::EmojiChooser::new();
        let picked = picked.clone();
        chooser.connect_emoji_picked(move |_, emoji| picked(emoji));
        place_like(&chooser, &pop);
        pop.popdown();
        chooser.popup();
    }));
    let clear = ui::text_button(tr!("No icon"), "pill", move || {
        selection.set_selected(gtk::INVALID_LIST_POSITION);
        pick("");
    });
    foot.append(&clear);
    body.append(&foot);
    pop.popup();
    if let Some(at) = at {
        // Once the grid has measured itself.
        glib::timeout_add_local_once(std::time::Duration::from_millis(100), move || {
            view.scroll_to(at as u32, gtk::ListScrollFlags::NONE, None);
        });
    }
}

// ---- app icon ----

/// The name of an app icon's style, `columns` for one.
fn style_title(style: &str) -> &str {
    match style {
        "columns" => tr!("Columns"),
        "roadmap" => tr!("Roadmap"),
        "checkmark" => tr!("Check"),
        "stack" => tr!("Stack"),
        "cycle" => tr!("Cycle"),
        "forward" => tr!("Forward"),
        "modules" => tr!("Modules"),
        "progress" => tr!("Progress"),
        "checklist" => tr!("Checklist"),
        "focus" => tr!("Focus"),
        other => other,
    }
}

fn look_title(look: &str) -> &'static str {
    if look == "light" { tr!("Light") } else { tr!("Dark") }
}

/// The style and look in an app icon's name: `columns-dark` is `("columns", "dark")`.
fn style_and_look(name: &str) -> (&str, &str) {
    name.split_once('-').unwrap_or((name, "dark"))
}

fn app_icon(name: &str, size: i32) -> gtk::Image {
    let picture = gtk::Image::from_paintable(crate::assets::icon_texture(name).as_ref());
    picture.set_pixel_size(size);
    picture
}

/// The app icon as a button that opens the choice: a light or a dark tile, and ten marks. `pick`
/// says whether the icon could be put in place.
pub fn app_icon_button(current: &str, pick: impl Fn(&'static str) -> bool + 'static) -> gtk::Button {
    let chosen = Rc::new(RefCell::new(current.to_string()));
    let face = ui::hbox(8);
    let button = ui::button(&face, "pill", tr!("Launchers may show the new icon only after you log in again."), || {});
    button.set_halign(gtk::Align::Start);
    let show_face = Rc::new(move |name: &str| {
        while let Some(child) = face.first_child() {
            face.remove(&child);
        }
        let (style, look) = style_and_look(name);
        face.append(&app_icon(name, 24));
        face.append(&gtk::Label::new(Some(&format!("{} · {}", style_title(style), look_title(look)))));
    });
    show_face(current);
    let pick = Rc::new(pick);
    button.connect_clicked(move |button| {
        let body = ui::vbox(10);
        body.set_margin_top(6);
        body.set_margin_bottom(6);
        body.set_margin_start(6);
        body.set_margin_end(6);
        let tabs = ui::hbox(0);
        tabs.add_css_class("meridian-tabs");
        tabs.set_homogeneous(true);
        let grids = gtk::Stack::new();
        let mut looks: Vec<(&str, gtk::Button)> = Vec::new();
        let tiles: Rc<RefCell<Vec<(&str, gtk::Button)>>> = Rc::default();
        for look in ["light", "dark"] {
            let grid = gtk::Grid::new();
            grid.set_row_spacing(4);
            grid.set_column_spacing(4);
            grid.set_column_homogeneous(true);
            let names =
                crate::assets::ICONS.iter().map(|(name, _)| *name).filter(|name| style_and_look(name).1 == look);
            for (at, name) in names.enumerate() {
                let tile = ui::vbox(4);
                tile.append(&app_icon(name, 48));
                tile.append(&gtk::Label::new(Some(style_title(style_and_look(name).0))));
                let (pick, chosen, show_face, all) = (pick.clone(), chosen.clone(), show_face.clone(), tiles.clone());
                let on = *chosen.borrow() == name;
                let tile = ui::button(&tile, "bare swatch", "", move || {
                    if pick(name) {
                        chosen.replace(name.into());
                        show_face(name);
                        for (other, tile) in all.borrow().iter() {
                            mark(tile, *other == name);
                        }
                    }
                });
                mark(&tile, on);
                grid.attach(&tile, at as i32 % 5, at as i32 / 5, 1, 1);
                tiles.borrow_mut().push((name, tile));
            }
            grids.add_named(&grid, Some(look));
            looks.push((look, ui::button(&gtk::Label::new(Some(look_title(look))), "", "", || {})));
        }
        let shown = style_and_look(&chosen.borrow()).1.to_string();
        grids.set_visible_child_name(&shown);
        for (look, tab) in &looks {
            mark(tab, *look == shown);
            let (grids, look, looks) =
                (grids.clone(), *look, looks.iter().map(|(l, t)| (*l, t.downgrade())).collect::<Vec<_>>());
            tab.connect_clicked(move |_| {
                grids.set_visible_child_name(look);
                for (other, tab) in &looks {
                    if let Some(tab) = tab.upgrade() {
                        mark(&tab, *other == look);
                    }
                }
            });
            tabs.append(tab);
        }
        body.append(&tabs);
        body.append(&grids);
        let pop = popover(button, gtk::PositionType::Bottom, &body);
        // The tiles hold the list of tiles: let go, or they stay in memory.
        pop.connect_closed(move |_| tiles.borrow_mut().clear());
        pop.popup();
    });
    button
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
pub fn swatch(token: Option<&'static str>) -> gtk::DrawingArea {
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

pub fn mark(button: &gtk::Button, on: bool) {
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
