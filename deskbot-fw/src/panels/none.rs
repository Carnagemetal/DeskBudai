//! No screen: what's drawn goes nowhere.
pub struct Panel {
    pub send_us: u64,
}
impl Panel {
    pub fn cmd(&mut self, _: u8, _: &[u8]) {}
    pub fn fill_rect(&mut self, _: u16, _: u16, _: u16, _: u16, _: u16) {}
}
impl crate::face::Canvas for Panel {
    fn blit(&mut self, _: u16, _: u16, _: u16, _: u16, _: &[u8]) {}
}
