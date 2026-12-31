//! Village cards, seasonal calendar and the local connection list.
use serde::{Deserialize, Serialize};
use std::fmt::Write;

#[cfg(target_arch = "wasm32")]
mod browser;

pub const STORAGE_KEY: &str = "htk_salt_village_connections_2026";

#[derive(Deserialize)]
pub struct Dataset {
    pub villages: Vec<Village>,
    pub seasons: Vec<Season>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Village {
    pub id: String,
    pub name: String,
    pub district: String,
    households: u32,
    area_ha: u32,
    output_tons2026: u32,
    damage_percent: u8,
    status: String,
    status_level: String,
    specialty: String,
    note: String,
    map: Point,
}

#[derive(Deserialize)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Deserialize)]
pub struct Season {
    pub month: u8,
    name: String,
    #[serde(rename = "type")]
    kind: String,
    title: String,
    detail: String,
}

#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Connection {
    pub name: String,
    pub phone: String,
    pub village: String,
    #[serde(rename = "type")]
    pub purpose: String,
    pub qty: String,
    pub note: String,
    pub time: String,
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn number(n: u32) -> String {
    let raw = n.to_string();
    let mut out = String::new();
    for (i, ch) in raw.chars().enumerate() {
        if i != 0 && (raw.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(ch);
    }
    out
}

impl Dataset {
    pub fn parse(json: &str) -> serde_json::Result<Self> {
        serde_json::from_str(json)
    }
}

impl Village {
    pub fn card(&self) -> String {
        format!(
            r#"<article class="village-card" id="card-{}"><h3>🧂 {}</h3><p class="district">{}</p><span class="badge badge-{}">{}</span><dl><dt>Hộ diêm dân:</dt><dd>{} hộ</dd><dt>Diện tích:</dt><dd>{} ha</dd><dt>Sản lượng 2026:</dt><dd>{} tấn</dd><dt>Đặc sản:</dt><dd>{}</dd><dt>Thiệt hại lũ 2026:</dt><dd>{}% diện tích</dd></dl><div class="damage-bar" title="Thiệt hại {}%"><span style="width:{}%"></span></div><p>{}</p></article>"#,
            escape(&self.id),
            escape(&self.name),
            escape(&self.district),
            escape(&self.status_level),
            escape(&self.status),
            number(self.households),
            number(self.area_ha),
            number(self.output_tons2026),
            escape(&self.specialty),
            self.damage_percent,
            self.damage_percent,
            self.damage_percent,
            escape(&self.note)
        )
    }
    pub fn marker(&self) -> String {
        let Point { x, y } = self.map;
        let radius = if self.damage_percent >= 60 { 12 } else { 9 };
        format!(
            r#"<g class="marker" data-id="{}" tabindex="0" role="button" aria-label="Làng muối {}"><circle cx="{x}" cy="{y}" r="{radius}"></circle><text x="{}" y="{}">{}</text></g>"#,
            escape(&self.id),
            escape(&self.name),
            x + 16,
            y + 5,
            escape(&self.name)
        )
    }
    pub fn info(&self) -> String {
        format!(
            r#"<h3>🧂 {}</h3><p><strong>{}</strong></p><p>{} hộ · {} ha · {} tấn (2026)</p><p>Thiệt hại mưa lũ 2026: <strong style="color:#dc2626">{}%</strong></p><p>{}</p><p><em>{}</em></p>"#,
            escape(&self.name),
            escape(&self.district),
            number(self.households),
            number(self.area_ha),
            number(self.output_tons2026),
            self.damage_percent,
            escape(&self.status),
            escape(&self.note)
        )
    }
    pub fn option(&self) -> String {
        let (name, district) = (escape(&self.name), escape(&self.district));
        format!(r#"<option value="{name} ({district})">{name} – {district}</option>"#)
    }
}

impl Season {
    pub fn button(&self) -> String {
        format!(
            r#"<button type="button" class="month-cell month-{}" data-month="{}"><strong>{}</strong><small>{}</small></button>"#,
            escape(&self.kind),
            self.month,
            escape(&self.name),
            escape(&self.title)
        )
    }
    pub fn detail(&self) -> String {
        format!(
            "<strong>{}/2026 – {}</strong><br>{}",
            escape(&self.name),
            escape(&self.title),
            escape(&self.detail)
        )
    }
}

impl Connection {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.name.trim().is_empty() || self.phone.trim().is_empty() || self.village.is_empty() {
            return Err("❌ Vui lòng nhập họ tên, số điện thoại và chọn làng muối.");
        }
        if !(8..=15).contains(&self.phone.len())
            || !self
                .phone
                .bytes()
                .all(|c| c.is_ascii_digit() || b" +.-".contains(&c))
        {
            return Err("❌ Số điện thoại không hợp lệ (8–15 ký tự số).");
        }
        Ok(())
    }
    pub fn rows(items: &[Connection]) -> String {
        if items.is_empty() {
            return r#"<p class="empty-note">Chưa có đăng ký nào. Hãy là người đầu tiên kết nối với diêm dân!</p>"#.into();
        }
        let mut html = String::new();
        for (i, c) in items.iter().enumerate() {
            write!(html,r#"<div class="connect-item"><div class="ci-main"><strong>{}</strong> · {}<br>🧂 {} — {}"#,escape(&c.name),escape(&c.phone),escape(&c.village),escape(&c.purpose)).unwrap();
            if !c.qty.is_empty() {
                write!(html, " — {} tấn", escape(&c.qty)).unwrap();
            }
            if !c.note.is_empty() {
                write!(html, "<br><em>{}</em>", escape(&c.note)).unwrap();
            }
            write!(html,r#"<div class="ci-meta">Đăng ký: {} (lưu trên trình duyệt)</div></div><button type="button" class="btn-delete" data-index="{i}">Xóa</button></div>"#,escape(&c.time)).unwrap();
        }
        html
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_calendar_and_villages() {
        let d: Dataset = serde_json::from_str(include_str!("../data/mock.json")).unwrap();
        assert_eq!(d.villages.len(), 5);
        assert_eq!(
            d.seasons.iter().map(|s| s.month).collect::<Vec<_>>(),
            (1..=12).collect::<Vec<_>>()
        );
        assert!(d.seasons[10].detail().contains("Lũ sông Kôn"));
        assert!(d.villages[0].card().contains("6.200 tấn"));
        assert!(d.villages[0].marker().contains("r=\"12\""));
        assert!(d.villages[2].marker().contains("r=\"9\""));
        assert_eq!(number(1_005_026), "1.005.026");
    }
    #[test]
    fn keeps_previous_storage_schema_and_escapes_names() {
        let json = r#"[{"name":"A & <B>","phone":"0123-4567","village":"Test","type":"Thu mua muối","qty":"5","note":"<script>","time":"09/11/2026"}]"#;
        let list: Vec<Connection> = serde_json::from_str(json).unwrap();
        assert_eq!(list[0].validate(), Ok(()));
        let html = Connection::rows(&list);
        assert!(html.contains("A &amp; &lt;B&gt;"));
        assert!(html.contains("Thu mua muối — 5 tấn"));
        assert!(!html.contains("<script>"));
        assert_eq!(serde_json::to_string(&list).unwrap(), json);
    }
    #[test]
    fn phone_validation_and_required_fields() {
        let mut c = Connection::default();
        assert!(c.validate().is_err());
        c.name = "An".into();
        c.village = "Cát Hải".into();
        for phone in ["1234567", "12345678!", "1234567890123456"] {
            c.phone = phone.into();
            assert!(c.validate().is_err());
        }
        for phone in ["01234567", "+84 912.345-678"] {
            c.phone = phone.into();
            assert_eq!(c.validate(), Ok(()));
        }
    }
}
