use super::{Connection, Dataset, STORAGE_KEY, Season, Village};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    Element, Event, HtmlFormElement, HtmlInputElement, HtmlSelectElement, KeyboardEvent, Response,
    Storage, Window,
};

type Result<T> = std::result::Result<T, JsValue>;

fn window() -> Result<Window> {
    web_sys::window().ok_or_else(|| "Thiếu cửa sổ trình duyệt".into())
}
fn element(id: &str) -> Result<Element> {
    window()?
        .document()
        .and_then(|doc| doc.get_element_by_id(id))
        .ok_or_else(|| format!("Thiếu #{id}").into())
}
fn on(el: &Element, event: &str, callback: impl Fn(Event) -> Result<()> + 'static) -> Result<()> {
    let handler = Closure::<dyn Fn(Event)>::new(move |ev| {
        if callback(ev).is_err() {
            let _ = message(
                "❌ Không thể cập nhật. Hãy kiểm tra quyền lưu trữ trên trình duyệt.",
                "err",
            );
        }
    });
    el.add_event_listener_with_callback(event, handler.as_ref().unchecked_ref())?;
    handler.forget(); // Fixed set of handlers for the lifetime of the page.
    Ok(())
}
fn message(text: &str, state: &str) -> Result<()> {
    let box_el = element("form-msg")?;
    box_el.set_text_content(Some(text));
    box_el.set_class_name(&format!("form-msg {state}"));
    Ok(())
}

fn select(parent: &Element, button: &Element, detail: &Element, html: &str) -> Result<()> {
    if let Some(active) = parent.query_selector(".active")? {
        active.class_list().remove_1("active")?;
    }
    button.class_list().add_1("active")?;
    detail.set_inner_html(html);
    Ok(())
}
fn calendar(seasons: &[Season]) -> Result<()> {
    let calendar = element("season-calendar")?;
    let buttons = seasons.iter().map(Season::button).collect::<String>();
    calendar.set_inner_html(&(buttons + r#"<div class="legend" style="grid-column:1/-1"><span><i style="background:#16a34a"></i>Cao điểm vụ muối</span><span><i style="background:#f59e0b"></i>Mùa nắng – sản xuất/chuẩn bị</span><span><i style="background:#dc2626"></i>Mùa mưa lũ 2026 – ngừng sản xuất</span></div>"#));
    for s in seasons {
        let btn = calendar
            .query_selector(&format!("[data-month='{}']", s.month))?
            .ok_or("Thiếu tháng")?;
        let panel = element("season-detail")?;
        let detail = s.detail();
        if s.month == 11 {
            select(&calendar, &btn, &panel, &detail)?;
        }
        let (parent, button) = (calendar.clone(), btn.clone());
        on(&btn, "click", move |_| {
            select(&parent, &button, &panel, &detail)
        })?;
    }
    Ok(())
}
fn map(villages: &[Village]) -> Result<()> {
    let group = element("map-markers")?;
    group.set_inner_html(&villages.iter().map(Village::marker).collect::<String>());
    for v in villages {
        let marker = group
            .query_selector(&format!("[data-id='{}']", v.id))?
            .ok_or("Thiếu vị trí")?;
        for kind in ["click", "keydown"] {
            let (parent, button, panel, html) = (
                group.clone(),
                marker.clone(),
                element("map-info")?,
                v.info(),
            );
            on(&marker, kind, move |event| {
                if let Some(key) = event.dyn_ref::<KeyboardEvent>() {
                    if !matches!(key.key().as_str(), "Enter" | " ") {
                        return Ok(());
                    }
                    event.prevent_default();
                }
                select(&parent, &button, &panel, &html)
            })?;
        }
    }
    Ok(())
}

fn storage() -> Result<Storage> {
    window()?
        .local_storage()?
        .ok_or_else(|| "Trình duyệt đã tắt localStorage".into())
}
fn connections() -> Result<Vec<Connection>> {
    let Some(json) = storage()?.get_item(STORAGE_KEY)? else {
        return Ok(vec![]);
    };
    // Refuse to overwrite malformed saved data.
    serde_json::from_str(&json).map_err(|err| err.to_string().into())
}
fn save(items: &[Connection]) -> Result<()> {
    let json = serde_json::to_string(items).map_err(|e| e.to_string())?;
    storage()?.set_item(STORAGE_KEY, &json)?;
    element("connect-list")?.set_inner_html(&Connection::rows(items));
    Ok(())
}
fn registration(villages: &[Village]) -> Result<()> {
    let options = villages.iter().map(Village::option).collect::<String>();
    element("f-village")?.insert_adjacent_html("beforeend", &options)?;
    let list = element("connect-list")?;
    match connections() {
        Ok(saved) => list.set_inner_html(&Connection::rows(&saved)),
        Err(_) => message(
            "❌ Không đọc được đăng ký đã lưu. Dữ liệu cũ vẫn được giữ nguyên.",
            "err",
        )?,
    }
    // Delegation avoids accumulating handlers when the list is refreshed.
    on(&list, "click", |event| {
        let Some(btn) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
            return Ok(());
        };
        let Some(index) = btn
            .get_attribute("data-index")
            .and_then(|s| s.parse::<usize>().ok())
        else {
            return Ok(());
        };
        let mut saved = connections()?;
        if index < saved.len() {
            saved.remove(index);
            save(&saved)?;
        }
        Ok(())
    })?;
    on(&element("connect-form")?, "submit", |event| {
        event.prevent_default();
        fn input(id: &str) -> Result<String> {
            Ok(element(id)?
                .dyn_into::<HtmlInputElement>()?
                .value()
                .trim()
                .to_owned())
        }
        fn selected(id: &str) -> Result<String> {
            Ok(element(id)?.dyn_into::<HtmlSelectElement>()?.value())
        }
        let c = Connection {
            name: input("f-name")?,
            phone: input("f-phone")?,
            village: selected("f-village")?,
            purpose: selected("f-type")?,
            qty: input("f-qty")?,
            note: input("f-note")?,
            time: js_sys::Date::new_0()
                .to_locale_string("vi-VN", &JsValue::UNDEFINED)
                .into(),
        };
        if let Err(msg) = c.validate() {
            return message(msg, "err");
        }
        let mut saved = connections()?;
        saved.insert(0, c);
        save(&saved)?;
        element("connect-form")?
            .dyn_into::<HtmlFormElement>()?
            .reset();
        message(
            "✅ Đã lưu đăng ký! HTK sẽ hỗ trợ kết nối qua hotline 0396241674.",
            "ok",
        )
    })?;
    Ok(())
}

async fn load() -> Result<()> {
    let response = JsFuture::from(window()?.fetch_with_str("/data/mock.json"))
        .await?
        .dyn_into::<Response>()?;
    if !response.ok() {
        return Err(format!("HTTP {}", response.status()).into());
    }
    let body = JsFuture::from(response.text()?)
        .await?
        .as_string()
        .ok_or("Thiếu dữ liệu")?;
    let dataset = Dataset::parse(&body).map_err(|e| e.to_string())?;
    element("village-list")?.set_inner_html(
        &dataset
            .villages
            .iter()
            .map(Village::card)
            .collect::<String>(),
    );
    calendar(&dataset.seasons)?;
    map(&dataset.villages)?;
    registration(&dataset.villages)
}
#[wasm_bindgen(start)]
pub async fn start() -> Result<()> {
    if let Err(err) = load().await {
        let panel = element("village-list")?;
        panel.set_inner_html(r#"<p class="form-msg err">Không tải được dữ liệu mô phỏng (<span id="reason"></span>). Vui lòng thử lại hoặc gọi HTK: <a href="tel:0396241674">0396241674</a>.</p>"#);
        element("reason")?
            .set_text_content(Some(&err.as_string().unwrap_or_else(|| "lỗi mạng".into())));
    }
    Ok(())
}
