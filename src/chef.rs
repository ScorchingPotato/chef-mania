use macroquad::prelude::*;

use crate::{object::Item, particle::Particle};

/// Check if two line segments intersect
fn lines_intersect(a1: Vec2, a2: Vec2, b1: Vec2, b2: Vec2) -> bool {
    fn ccw(a: Vec2, b: Vec2, c: Vec2) -> bool {
        (c.y - a.y) * (b.x - a.x) > (b.y - a.y) * (c.x - a.x)
    }
    ccw(a1, b1, b2) != ccw(a2, b1, b2) && ccw(a1, a2, b1) != ccw(a1, a2, b2)
}

/// Check if a line segment intersects any edge of a rect
fn line_intersects_rect(p1: Vec2, p2: Vec2, rect: &Rect) -> bool {
    let tl = rect.point(); // top-left
    let tr = tl + vec2(rect.w, 0.0);
    let br = tl + vec2(rect.w, rect.h);
    let bl = tl + vec2(0.0, rect.h);

    let edges = [(tl, tr), (tr, br), (br, bl), (bl, tl)];

    edges.iter().any(|(a, b)| lines_intersect(p1, p2, *a, *b))
}

pub fn find_path_clumsy(start: Vec2, goal: Vec2, obstacles: Box<[Rect]>) -> Vec<Vec2> {
    // Direct line?
    if obstacles
        .iter()
        .all(|r| !line_intersects_rect(start, goal, r))
    {
        return vec![goal]; // easy path
    }

    // Otherwise try offset paths
    let mut waypoints = vec![];
    let mut direction = (goal - start).normalize();
    let mut angle_offsets = [15.0, -15.0, 30.0, -30.0, 45.0, -45.0];

    for angle in angle_offsets {
        let rotated = rotate_vec(direction, angle * 0.01745);
        let candidate = start + rotated * 80.0; // move around 80px sideways

        // If no obstacle blocks this intermediate point
        if obstacles
            .iter()
            .all(|r| !line_intersects_rect(start, candidate, r))
        {
            waypoints.push(candidate);
            waypoints.push(goal);
            break;
        }
    }

    // fallback: no path found
    if waypoints.is_empty() {
        waypoints.push(goal);
    }

    waypoints
}

fn rotate_vec(v: Vec2, angle: f32) -> Vec2 {
    let (sin, cos) = angle.sin_cos();
    vec2(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Chef {
    pub health: i8,
    pub pos: Vec2,
    pub rect: Rect,
    pub hold: Option<Item>,
    pub throw: Option<(Item, usize)>,
    pub loot: Item,
    pub path: Vec<Vec2>,
    rot: f32,
    rotdir: bool,
    pub dead: bool,
}

impl Chef {
    pub fn new(pos: Vec2, loot: Item) -> Self {
        Self {
            health: 2,
            pos,
            rect: Rect {
                x: pos.x,
                y: pos.y,
                w: 100.,
                h: 100.,
            },
            hold: None,
            throw: None,
            loot,
            path: Vec::new(),
            rot: 0.,
            rotdir: false,
            dead: false,
        }
    }
    pub fn draw(&self, text: &Texture2D, anchor: Vec2) {
        draw_texture_ex(
            text,
            self.pos.x + anchor.x,
            self.pos.y + anchor.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(100., 100.)),
                rotation: self.rot,
                ..Default::default()
            },
        );
    }

    pub fn update(&mut self, anchor: Vec2) -> bool {
        if self.dead {
            self.throw = None;
            self.hold = None;
            if self.path.is_empty() {
                return false;
            }
            self.pos -= self.path[0].normalize() * 15.;
            self.rot += 0.5;
            if self.pos.x + anchor.x > screen_width() + 100.
                || self.pos.x + anchor.x < 0.
                || self.pos.y + anchor.y > screen_width() + 100.
                || self.pos.y + anchor.y < 0.
            {
                return true;
            }
        }
        if self.throw.is_some() {
            let (throw, l) = self.throw.as_mut().unwrap();
            throw.pos += throw.velocity * *l as f32;
            throw.rect.x += throw.velocity.x * *l as f32;
            throw.rect.y += throw.velocity.y * *l as f32;

            if l.clone() == 0 {
                self.throw = None;
            } else {
                *l -= 1;
            }
        }
        false
    }

    pub fn walk(&mut self) -> Option<Particle> {
        if self.dead {
            return None;
        }
        if let Some(n) = self.path.get(0) {
            if (*n - self.pos).abs().x <= 8. && (*n - self.pos).abs().y <= 8. {
                self.path.remove(0);
                return None;
            };
            let dir = (*n - self.pos).normalize();
            self.pos += dir * 3.0;
            self.rect.x = self.pos.x;
            self.rect.y = self.pos.y;

            if self.rot.abs() > 0.17 {
                self.rotdir = !self.rotdir;
            };
            self.rot += 0.04
                * match self.rotdir {
                    true => 1.,
                    false => -1.,
                };
            if rand::rand() < u32::MAX / 30 {
                Some(Particle::new(self.pos + vec2(25., 80.)))
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn throw(&mut self, target: Vec2) {
        if self.dead {
            return;
        }
        if let Some(mut hold) = self.hold.clone() {
            hold.pos.x = self.pos.x + 30.;
            hold.pos.y = self.pos.y + 40.;
            hold.rect.x = hold.pos.x;
            hold.rect.y = hold.pos.y;
            hold.velocity = (target - self.pos).normalize() / 2.;

            self.throw = Some((hold, 30));
        }
    }
}
