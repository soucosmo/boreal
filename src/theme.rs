use egui::{Color32, Visuals};


pub struct BorealTheme;


impl BorealTheme {
    pub const BG: Color32 = Color32::from_rgb(0x0B, 0x12, 0x20); // #0B1220
    pub const GREEN: Color32 = Color32::from_rgb(0x0A, 0xE9, 0x8A); // #0AE98A
    pub const CYAN: Color32 = Color32::from_rgb(0x6E, 0xE7, 0xF9); // #6EE7F9
    pub const VIOLET: Color32 = Color32::from_rgb(0xA7, 0x8B, 0xFA); // #A78BFA
    pub const SKY: Color32 = Color32::from_rgb(0x0E, 0xA5, 0xE9); // #0EA5E9


    pub fn visuals() -> Visuals {
        let mut v = Visuals::dark();
        v.panel_fill = Self::BG;
        v.override_text_color = Some(Color32::from_gray(230));
        v
    }
}