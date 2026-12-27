//! Regenerate the Nordic key reference without a physical keyboard.
use apex_pro_control::{actuation::adjustable, layout};
use std::fmt::Write;

fn table() -> String {
    let mut csv = String::from(
        "usage_hex,label,row,x_quarter_pitch,width_quarter_pitch,height_rows,actuation_editor\n",
    );
    for key in layout() {
        let side = match key.id {
            224..=227 => "Left ",
            228 | 229 | 231 => "Right ",
            _ => "",
        };
        let id = key.id;
        let label = match key.label {
            "+" => "Plus",
            "-" => "Hyphen",
            "−" => "Minus",
            "'" => "Apostrophe",
            "," => "Comma",
            "." => "Period",
            other => other,
        };
        writeln!(
            csv,
            "0x{id:02X},{side}{label},{},{},{},{},{}",
            key.y,
            key.x,
            key.width,
            key.height,
            adjustable(id)
        )
        .unwrap();
    }
    csv
}
fn main() {
    print!("{}", table())
}
#[test]
fn matches_published_table() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/nordic-iso.csv");
    assert_eq!(
        std::fs::read_to_string(path).unwrap().replace("\r\n", "\n"),
        table()
    )
}
