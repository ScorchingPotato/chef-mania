use macroquad::prelude::*;

use crate::{object::Item, particle::Particle};

pub struct Player {
    texture: Texture2D,
    pub health: i8,
    pub pos: Vec2,
    rot: f32,
    rotdir: bool,
    pub hold: Option<Item>,
    pub throw: Option<(Item, u8)>,
}

impl Player {
    pub async fn new() -> Self {
        Self {
            texture: load_texture("assets/player.png").await.unwrap(),
            health: 5,
            pos: vec2(0., 0.),
            rot: 0.0,
            rotdir: true,
            hold: None,
            throw: None,
        }
    }

    pub fn draw(&self) {
        let (x, y) = (screen_width() / 2. - 50., screen_height() / 2. - 50.);
        draw_texture_ex(
            &self.texture,
            x,
            y,
            WHITE,
            DrawTextureParams {
                rotation: self.rot,
                dest_size: Some(vec2(100., 100.)),
                ..Default::default()
            },
        );
    }

    pub fn update(&mut self) -> Option<Item> {
        if self.throw.is_some() {
            let (throw, l) = self.throw.as_mut().unwrap();
            throw.pos += throw.velocity * *l as f32;
            throw.rect.x += throw.velocity.x * *l as f32;
            throw.rect.y += throw.velocity.y * *l as f32;

            if l.clone() == 0 {
                let r = Some(throw.clone());
                self.throw = None;
                r
            } else {
                *l -= 1;
                None
            }
        } else {
            None
        }
    }

    pub fn get_raw_pos(&self) -> Vec2 {
        vec2(screen_width() / 2. - 50., screen_height() / 2. - 50.)
    }

    pub fn grab(&mut self, mut item: Item) -> Option<Item> {
        let r = self.hold.clone();
        item.pos.x = self.get_raw_pos().x + 30.;
        item.pos.y = self.get_raw_pos().y + 40.;
        item.rect.x = item.pos.x;
        item.rect.y = item.pos.y;
        self.hold = Some(item);
        if let Some(mut d) = r {
            d.pos.x = self.get_raw_pos().x - self.pos.x + 30.;
            d.pos.y = self.get_raw_pos().y - self.pos.y + 40.;
            d.rect.x = d.pos.x;
            d.rect.y = d.pos.y;

            return Some(d);
        } else {
            None
        }
    }

    pub fn throw(&mut self) {
        if let Some(mut hold) = self.hold.clone() {
            hold.pos.x = self.get_raw_pos().x - self.pos.x + 30.;
            hold.pos.y = self.get_raw_pos().y - self.pos.y + 40.;
            hold.rect.x = hold.pos.x;
            hold.rect.y = hold.pos.y;
            hold.velocity =
                (vec2(mouse_position().0, mouse_position().1) - self.get_raw_pos()).normalize();

            self.throw = Some((hold, 30));
        }
        self.hold = None;
    }

    pub fn walk(&mut self, dir: Vec2) -> Option<Particle> {
        if dir == Vec2::ZERO {
            self.rot = 0.;
            return None;
        }
        self.pos += dir.normalize() * 8.;
        if self.rot.abs() > 0.17 {
            self.rotdir = !self.rotdir
        }
        if self.pos.x >= 1500. {
            self.pos.x = 1500.
        } else if self.pos.x <= -1500. {
            self.pos.x = -1500.
        }
        if self.pos.y >= 1500. {
            self.pos.y = 1500.
        } else if self.pos.y <= -1500.0 {
            self.pos.y = -1500.0
        }
        self.rot += 0.04
            * match self.rotdir {
                true => 1.,
                false => -1.,
            };
        if rand::rand() < u32::MAX / 30 {
            return Some(Particle::new(vec2(
                screen_width() / 2. - 25. - self.pos.x,
                screen_height() / 2. + 40. - self.pos.y,
            )));
        }
        None
    }
}
