//! The title bar, and the sidebar: every project by name, the open one with its tabs, then its pins,
//! modules, and labels.

use gtk::prelude::*;
use gtk4 as gtk;
use meridian_core::PinKind;

use crate::l10n::tr;
use crate::ui::{self, Glyph};
use crate::{A, Filter, View, dialogs};

fn row(icon: &impl IsA<gtk::Widget>, text: &str, trailing: &str, selected: bool, f: impl Fn() + 'static) -> gtk::Box {
    let row = ui::tab_stop(gtk::Orientation::Horizontal, 10);
    row.add_css_class("meridian-row");
    if selected {
        row.add_css_class("meridian-sel");
    }
    row.append(icon);
    let label = ui::lbl(text, "");
    label.set_hexpand(true);
    row.append(&label);
    if !trailing.is_empty() {
        row.append(&ui::lbl(trailing, "dim small"));
    }
    ui::on_click(&row, f);
    row
}

/// The app's name on the left and search in the middle; GTK adds the window buttons.
pub fn title_bar(app: &A) {
    let start = &app.title_start;
    ui::clear(start);
    let a = app.clone();
    start.append(&ui::button(&ui::icon("list"), "bare", tr!("Hide or show the sidebar"), move || a.toggle_sidebar()));
    let logo = gtk::Image::from_paintable(crate::assets::icon_texture(&app.st.borrow().icon).as_ref());
    logo.set_pixel_size(18);
    start.append(&logo);
    start.append(&ui::lbl("Meridian", "strong"));

    let hint = ui::hbox(8);
    hint.append(&ui::icon("search"));
    let text = ui::lbl(tr!("Search"), "");
    text.set_hexpand(true);
    hint.append(&text);
    hint.append(&ui::lbl("Ctrl K", "small"));
    let a = app.clone();
    let search = ui::button(&hint, "title-search", tr!("Search"), move || dialogs::palette(&a));
    search.set_size_request(340, -1);
    // The label inside expands; the button itself stays this wide.
    search.set_hexpand(false);
    search.set_halign(gtk::Align::Center);
    app.title.set_title_widget(Some(&search));
}

pub fn build(app: &A) {
    let bar = &app.sidebar;
    ui::clear(bar);
    let s = app.st.borrow();

    let a = app.clone();
    bar.append(&row(&ui::icon("compose"), tr!("New work item" as "sidebar"), "Ctrl N", false, move || {
        dialogs::new_task(&a, None)
    }));

    let list = ui::vbox(1);
    let tabs = [
        (View::Overview, "grid", tr!("Overview")),
        (View::Items, "layers", tr!("Work items")),
        (View::Modules, "cube", tr!("Modules")),
        (View::Labels, "tag", tr!("Labels")),
    ];
    // A module or label row below is the selected one when the filter is just that row.
    let shortcut = s.modules.iter().any(|m| s.filter == Filter::module(&m.id))
        || s.labels.iter().any(|l| s.filter == Filter::label(&l.id));
    let a = app.clone();
    list.append(&row(&ui::icon("home"), tr!("Home"), "Ctrl 0", s.view == View::Home, move || a.go(View::Home)));

    let head = ui::hbox(0);
    let title = ui::lbl(tr!("Projects"), "section");
    title.set_hexpand(true);
    head.append(&title);
    let a = app.clone();
    let add = ui::button(&ui::icon("plus"), "bare", tr!("New project (Ctrl Shift N)"), move || {
        dialogs::edit_project(&a, None)
    });
    add.set_valign(gtk::Align::End);
    head.append(&add);
    list.append(&head);
    for (index, project) in s.projects.iter().enumerate() {
        let open = project.id == s.pid;
        let (a, pid) = (app.clone(), project.id.clone());
        let project_row = row(&ui::project_tile(project, 18), &project.name, "", false, move || a.open_project(&pid));
        if open {
            project_row.add_css_class("meridian-strong");
        }
        if index < 9 {
            project_row.set_tooltip_text(Some(&format!("{} (Alt {})", project.name, index + 1)));
        }
        let (a, p, target) = (app.clone(), project.clone(), project_row.clone());
        ui::on_right_click(&project_row, move |x, y| {
            ui::context_menu(&target, x, y, dialogs::project_items(&a, &p));
        });
        list.append(&project_row);
        if !open {
            continue;
        }
        for (view, icon, title) in tabs {
            let a = app.clone();
            let tab = row(&ui::icon(icon), title, "", s.view == view && !shortcut, move || a.go(view));
            tab.add_css_class("meridian-nested");
            list.append(&tab);
        }
    }

    if !s.pins.is_empty() {
        list.append(&ui::lbl(tr!("Pinned"), "section"));
    }
    for (at, pin) in s.pins.iter().enumerate() {
        let pin_row = match pin.kind {
            PinKind::Task => {
                let Some(task) = s.tasks.iter().find(|t| t.id == pin.item_id) else { continue };
                let key = s.projects.iter().find(|p| p.id == s.pid).map(|p| p.key.clone()).unwrap_or_default();
                let (a, id) = (app.clone(), task.id.clone());
                let selected = s.selected.as_ref() == Some(&task.id);
                row(
                    &ui::glyph(Glyph::Kind(task.kind), 16),
                    &task.title,
                    &format!("{key}-{}", task.number),
                    selected,
                    move || {
                        a.st.borrow_mut().view = View::Items;
                        a.select(Some(id.clone()));
                    },
                )
            }
            PinKind::Module => {
                let Some(module) = s.modules.iter().find(|m| m.id == pin.item_id) else { continue };
                let (a, id) = (app.clone(), module.id.clone());
                row(&ui::icon("cube"), &module.name, "", false, move || a.show_items(Filter::module(&id)))
            }
            // Cycles were removed from the app; the core still stores them.
            PinKind::Cycle => continue,
        };
        let (a, pin, last, target) = (app.clone(), pin.clone(), s.pins.len() - 1, pin_row.clone());
        ui::on_right_click(&pin_row, move |x, y| {
            let mut items = Vec::new();
            for (title, to) in [(tr!("Move up"), at.wrapping_sub(1)), (tr!("Move down"), at + 1)] {
                if to <= last {
                    let (a, id) = (a.clone(), pin.id.clone());
                    items.push(ui::item(title, move || {
                        a.act(a.store.move_pin(id.clone(), to as u32));
                    }));
                }
            }
            let (a, pin) = (a.clone(), pin.clone());
            items.push(ui::item(tr!("Unpin"), move || a.toggle_pin(pin.kind, &pin.item_id, true)));
            ui::context_menu(&target, x, y, items);
        });
        list.append(&pin_row);
    }

    if !s.modules.is_empty() {
        list.append(&ui::lbl(tr!("Modules"), "section"));
    }
    for module in &s.modules {
        let (a, id) = (app.clone(), module.id.clone());
        let selected = s.filter == Filter::module(&module.id);
        let module_row = row(&ui::icon("cube"), &module.name, "", selected, move || a.show_items(Filter::module(&id)));
        let (a, id, target) = (app.clone(), module.id.clone(), module_row.clone());
        let pinned = s.pins.iter().any(|p| p.kind == PinKind::Module && p.item_id == module.id);
        ui::on_right_click(&module_row, move |x, y| {
            let (a, id) = (a.clone(), id.clone());
            let pin = ui::item(if pinned { tr!("Unpin") } else { tr!("Pin") }, move || {
                a.toggle_pin(PinKind::Module, &id, pinned)
            });
            ui::context_menu(&target, x, y, vec![pin]);
        });
        list.append(&module_row);
    }

    if !s.labels.is_empty() {
        list.append(&ui::lbl(tr!("Labels"), "section"));
    }
    for label in &s.labels {
        let (a, id) = (app.clone(), label.id.clone());
        let selected = s.filter == Filter::label(&label.id);
        list.append(&row(
            &ui::glyph(Glyph::Dot(ui::Rgb::token(&label.color)), 12),
            &label.name,
            "",
            selected,
            move || a.show_items(Filter::label(&id)),
        ));
    }

    let scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vadjustment(&app.adjustment("sidebar"))
        .vexpand(true)
        .child(&list)
        .build();
    bar.append(&scroller);

    let a = app.clone();
    bar.append(&row(&ui::icon("gear"), tr!("Settings"), "Ctrl ,", false, move || dialogs::settings(&a)));
}
