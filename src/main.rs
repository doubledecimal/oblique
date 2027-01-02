mod files;
mod kernel;
mod notebook;

use std::io;
use std::sync::{Arc, Mutex};

use adw::prelude::*;
use gtk::{gio, glib};
use sourceview5::prelude::*;

use kernel::Kernel;
use notebook::NbCell;

const APP_ID: &str = "io.github.doubledecimal.Oblique";
type SharedKernel = Arc<Mutex<Option<Kernel>>>;

fn main() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &adw::Application) {
    let kernel = Arc::new(Mutex::new(None));

    let cells = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(24)
        .margin_top(12)
        .margin_bottom(12)
        .margin_start(12)
        .margin_end(12)
        .build();
    cells.append(&build_cell(&kernel));

    let add = gtk::Button::builder()
        .icon_name("list-add-symbolic")
        .tooltip_text("Add Cell")
        .build();
    let add_cells = cells.clone();
    add.connect_clicked(move |_| {
        add_cells.append(&build_cell(&kernel));
    });

    let save = gtk::Button::builder()
        .icon_name("document-save-symbolic")
        .tooltip_text("Save")
        .build();
    let save_cells = cells.clone();
    save.connect_clicked(move |save| {
        let text = notebook::to_ipynb(&read_cells(&save_cells));
        glib::spawn_future_local(save_as(save.clone(), text));
    });

    let scroller = gtk::ScrolledWindow::builder().child(&cells).build();

    let header = adw::HeaderBar::new();
    header.pack_start(&add);
    header.pack_end(&save);

    let view = adw::ToolbarView::new();
    view.add_top_bar(&header);
    view.set_content(Some(&scroller));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Oblique")
        .default_width(800)
        .default_height(600)
        .content(&view)
        .build();

    window.present();
}

fn build_cell(kernel: &SharedKernel) -> gtk::Box {
    let buffer = sourceview5::Buffer::new(None);
    let languages = sourceview5::LanguageManager::default();
    buffer.set_language(languages.language("python3").as_ref());

    let dark = adw::StyleManager::default().is_dark();
    let scheme_name = if dark { "Adwaita-dark" } else { "Adwaita" };
    let schemes = sourceview5::StyleSchemeManager::default();
    buffer.set_style_scheme(schemes.scheme(scheme_name).as_ref());

    let editor = sourceview5::View::builder()
        .buffer(&buffer)
        .monospace(true)
        .show_line_numbers(true)
        .auto_indent(true)
        .insert_spaces_instead_of_tabs(true)
        .tab_width(4)
        .top_margin(8)
        .bottom_margin(8)
        .hexpand(true)
        .build();

    let output = gtk::Label::builder()
        .xalign(0.0)
        .selectable(true)
        .wrap(true)
        .build();
    output.add_css_class("monospace");

    let run = cell_button("media-playback-start-symbolic", "Run");

    let kernel = Arc::clone(kernel);
    let run_output = output.clone();
    run.connect_clicked(move |run| {
        let (start, end) = buffer.bounds();
        let code = buffer.text(&start, &end, false);
        let run = run.clone();
        let run_output = run_output.clone();
        let kernel = Arc::clone(&kernel);

        glib::spawn_future_local(async move {
            run.set_sensitive(false);
            run_output.set_label("Running...");

            let result = gio::spawn_blocking(move || run_code(&kernel, &code))
                .await
                .expect("run_code should not panic");

            match result {
                Ok(text) => run_output.set_label(&text),
                Err(error) => run_output.set_label(&format!("Kernel error: {error}")),
            }
            run.set_sensitive(true);
        });
    });

    let up = cell_button("go-up-symbolic", "Move Up");
    let down = cell_button("go-down-symbolic", "Move Down");

    let delete = cell_button("user-trash-symbolic", "Delete Cell");

    let row = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(6)
        .build();
    row.append(&run);
    row.append(&editor);
    row.append(&up);
    row.append(&down);
    row.append(&delete);

    let cell = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(12)
        .build();
    cell.append(&row);
    cell.append(&output);

    let weak_cell = cell.downgrade();
    up.connect_clicked(move |_| {
        if let Some(cell) = weak_cell.upgrade() {
            move_up(&cell);
        }
    });

    let weak_cell = cell.downgrade();
    down.connect_clicked(move |_| {
        if let Some(cell) = weak_cell.upgrade() {
            move_down(&cell);
        }
    });

    let weak_cell = cell.downgrade();
    delete.connect_clicked(move |_| {
        let Some(cell) = weak_cell.upgrade() else {
            return;
        };
        if let Some(cells) = cell.parent().and_downcast::<gtk::Box>() {
            cells.remove(&cell);
        }
    });

    cell
}

fn cell_button(icon: &str, tooltip: &str) -> gtk::Button {
    let button = gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(tooltip)
        .valign(gtk::Align::Start)
        .build();
    button.add_css_class("flat");
    button
}

fn move_up(cell: &gtk::Box) {
    if let Some(cells) = cell.parent().and_downcast::<gtk::Box>()
        && let Some(previous) = cell.prev_sibling()
    {
        cells.reorder_child_after(&previous, Some(cell));
    }
}

fn move_down(cell: &gtk::Box) {
    if let Some(cells) = cell.parent().and_downcast::<gtk::Box>()
        && let Some(next) = cell.next_sibling()
    {
        cells.reorder_child_after(cell, Some(&next));
    }
}

fn run_code(slot: &SharedKernel, code: &str) -> io::Result<String> {
    let mut slot = slot.lock().unwrap();
    let mut kernel = match slot.take() {
        Some(kernel) => kernel,
        None => Kernel::start()?,
    };
    let output = kernel.run(code)?;
    *slot = Some(kernel);
    Ok(output)
}

fn read_cell(cell: &gtk::Widget) -> Option<NbCell> {
    let row = cell.first_child()?;
    let run = row.first_child()?;
    let editor = run.next_sibling().and_downcast::<sourceview5::View>()?;
    let output = row.next_sibling().and_downcast::<gtk::Label>()?;

    let buffer = editor.buffer();
    let (start, end) = buffer.bounds();
    Some(NbCell {
        source: buffer.text(&start, &end, false).to_string(),
        output: output.text().to_string(),
    })
}

fn read_cells(cells: &gtk::Box) -> Vec<NbCell> {
    let mut found = Vec::new();
    let mut child = cells.first_child();
    while let Some(cell) = child {
        found.push(read_cell(&cell).expect("a cell holds a row and an output"));
        child = cell.next_sibling();
    }
    found
}

async fn save_as(button: gtk::Button, text: String) {
    let window = button.root().and_downcast::<gtk::Window>();
    let dialog = gtk::FileDialog::builder()
        .title("Save Notebook")
        .initial_name("Untitled.ipynb")
        .build();

    let Ok(file) = dialog.save_future(window.as_ref()).await else {
        return;
    };
    let Some(path) = file.path() else {
        return;
    };

    if let Err(error) = files::write_safely(&path, &text) {
        let alert = adw::AlertDialog::new(Some("Could Not Save"), Some(&error.to_string()));
        alert.add_response("ok", "OK");
        alert.present(Some(&button));
    }
}
