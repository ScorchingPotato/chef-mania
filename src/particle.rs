use macroquad::{
    prelude::*,
    rand::{self, gen_range},
};
pub struct Particle {
    lifetime: u8,
    pos: Vec2,
}

impl Particle {
    pub fn new(anchor: Vec2) -> Self {
        Self {
            lifetime: 0,
            pos: anchor,
        }
    }
    pub fn draw(&mut self, img: &Texture2D, anchor: Vec2) -> bool {
        draw_texture(img, self.pos.x + anchor.x, self.pos.y + anchor.y, WHITE);
        if self.lifetime > 10 {
            return false;
        } else {
            self.lifetime += 1;
        }
        self.pos += vec2(gen_range(-1., 1.), gen_range(-1., 1.));
        true
    }
}
