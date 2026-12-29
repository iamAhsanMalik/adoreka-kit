//! Browser-safe typed `web_sys` helpers (zero `document::eval`) and CSV encoding.

use adoreka_grid_core::export::csv_field;
use adoreka_grid_core::layout::GridLayout;

/// Converts a boolean flag into a presence-style HTML `data-*` attribute value.
pub const fn data_flag(active: bool) -> Option<&'static str> {
    if active { Some("true") } else { None }
}

/// Encodes string headers and body rows into RFC 4180 CSV text without cloning `rows`.
pub fn encode_csv(headers: &[&str], rows: &[Vec<String>]) -> String {
    let mut out = String::with_capacity((rows.len() + 1) * headers.len().max(1) * 12);
    for (idx, h) in headers.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(&csv_field(h));
    }
    out.push('\n');
    for row in rows {
        for (idx, cell) in row.iter().enumerate() {
            if idx > 0 {
                out.push(',');
            }
            out.push_str(&csv_field(cell));
        }
        out.push('\n');
    }
    out
}

/// Focuses the active keyboard-navigated cell inside `#<grid_dom_id>`.
#[cfg(target_arch = "wasm32")]
pub fn focus_kbd_cell_dom(grid_dom_id: &str) {
    use wasm_bindgen::JsCast;

    let selector = format!("#{grid_dom_id} [data-kbd-focus='true']");
    if let Some(el) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.query_selector(&selector).ok().flatten())
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let _ = el.focus();
    }
}

/// No-op focus helper on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn focus_kbd_cell_dom(_grid_dom_id: &str) {}

/// Captures pointer events onto the DOM element with `id` (used by column resize handles).
#[cfg(target_arch = "wasm32")]
pub fn set_pointer_capture_by_id(id: &str, pointer_id: i32) {
    if let Some(el) =
        web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(id))
    {
        let _ = el.set_pointer_capture(pointer_id);
    }
}

/// No-op pointer capture helper on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn set_pointer_capture_by_id(_id: &str, _pointer_id: i32) {}

/// Releases pointer capture from the DOM element with `id`.
#[cfg(target_arch = "wasm32")]
pub fn release_pointer_capture_by_id(id: &str, pointer_id: i32) {
    if let Some(el) =
        web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(id))
    {
        let _ = el.release_pointer_capture(pointer_id);
    }
}

/// No-op pointer release helper on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn release_pointer_capture_by_id(_id: &str, _pointer_id: i32) {}

/// Loads a persisted [`GridLayout`] from `window.localStorage` under `adoreka-grid:<key>`.
#[cfg(target_arch = "wasm32")]
pub fn load_layout(key: &str) -> Option<GridLayout> {
    let raw = web_sys::window()?
        .local_storage()
        .ok()??
        .get_item(&format!("adoreka-grid:{key}"))
        .ok()??;
    Some(GridLayout::decode(&raw))
}

/// No-op layout loader on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn load_layout(_key: &str) -> Option<GridLayout> {
    None
}

/// Saves a [`GridLayout`] snapshot to `window.localStorage` under `adoreka-grid:<key>`.
#[cfg(target_arch = "wasm32")]
pub fn save_layout(key: &str, layout: &GridLayout) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item(&format!("adoreka-grid:{key}"), &layout.encode());
    }
}

/// No-op layout saver on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn save_layout(_key: &str, _layout: &GridLayout) {}

/// Triggers a client-side file download via typed `web_sys` Blob + `<a download>` APIs.
#[cfg(target_arch = "wasm32")]
pub fn download_bytes(filename: &str, bytes: &[u8], mime: &str) {
    use wasm_bindgen::JsCast;

    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let array = js_sys::Uint8Array::from(bytes);
    let parts = js_sys::Array::of1(&array.into());
    let bag = web_sys::BlobPropertyBag::new();
    bag.set_type(mime);

    let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &bag) else {
        return;
    };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else {
        return;
    };

    if let Ok(el) = document.create_element("a")
        && let Ok(anchor) = el.dyn_into::<web_sys::HtmlAnchorElement>()
    {
        anchor.set_href(&url);
        anchor.set_download(filename);
        if let Some(body) = document.body() {
            let _ = body.append_child(&anchor);
            anchor.click();
            let _ = body.remove_child(&anchor);
        }
    }
    let _ = web_sys::Url::revoke_object_url(&url);
}

/// No-op file download helper on non-WASM targets.
#[cfg(not(target_arch = "wasm32"))]
pub fn download_bytes(_filename: &str, _bytes: &[u8], _mime: &str) {}

/// Triggers a UTF-8 CSV download in the browser via typed `web_sys` APIs.
pub fn download_csv(filename: &str, csv_content: &str) {
    download_bytes(filename, csv_content.as_bytes(), "text/csv;charset=utf-8");
}

/// Exports all rows matching active search, filters, and sort across all pages as CSV.
pub fn export_filtered_csv<T: Clone + PartialEq + 'static>(
    ctx: &crate::context::DataGridContext,
    rows_ctx: &crate::context::DataGridRowsContext<T>,
    filename: &str,
) {
    use std::rc::Rc;

    use dioxus::prelude::ReadableExt;

    use crate::column::GridColumn;

    let cols = rows_ctx.columns.read();
    let visible: Vec<&GridColumn<T>> =
        cols.iter().filter(|c| !ctx.is_column_hidden(c.key.as_ref())).collect();
    let headers: Vec<&str> = visible.iter().map(|c| c.label.as_ref()).collect();
    let project_row = |row: &T| -> Vec<String> {
        visible
            .iter()
            .map(|c| {
                if let Some(csv_fn) = c.csv {
                    csv_fn(row)
                } else if let Some(kv) = c.keyed_value {
                    format_cell_for_csv(&kv(row, c.key.as_ref()))
                } else if let Some(sk) = c.sort_key {
                    sk(row)
                } else if let Some(sn) = c.sort_num {
                    sn(row).to_string()
                } else {
                    String::new()
                }
            })
            .collect()
    };
    let rows_rc = Rc::clone(&rows_ctx.rows.read());
    let indices_rc = Rc::clone(&rows_ctx.filtered_indices.read());
    let body: Vec<Vec<String>> = if !indices_rc.is_empty() || *ctx.total.read() == 0 {
        indices_rc.iter().filter_map(|&i| rows_rc.get(i)).map(project_row).collect()
    } else {
        rows_ctx.page.read().rows.iter().map(project_row).collect()
    };
    download_csv(filename, &encode_csv(&headers, &body));
}

fn format_cell_for_csv(value: &adoreka_grid_core::CellValue) -> String {
    match value {
        adoreka_grid_core::CellValue::Empty => String::new(),
        adoreka_grid_core::CellValue::Text(s) => s.clone(),
        adoreka_grid_core::CellValue::Int(i) => i.to_string(),
        adoreka_grid_core::CellValue::Number(n) => n.to_string(),
        adoreka_grid_core::CellValue::Bool(b) => b.to_string(),
    }
}
