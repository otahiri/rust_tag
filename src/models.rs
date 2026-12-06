use std::collections::HashMap;

use bevy::prelude::*;

#[derive(Default, Resource)]
pub struct PlayerMap(HashMap<u32, Entity>);


#[derive(Debug)]
pub enum State {
    Spawn {
        cord: (f64, f64),
        color: (u8, u8, u8),
    },
    Move {
        dir: Vec2,
    },
    Collide {
        it: u8,
        new_it: u8,
    },
}

#[derive(Debug)]
pub struct Move {
    direction: Vec2,
}

impl Move {
    pub fn new(keys: &Res<ButtonInput<KeyCode>>) -> Self {
        let mut direction = Vec2::ZERO;

        if keys.pressed(KeyCode::KeyW) {
            direction.y += 1.0
        }
        if keys.pressed(KeyCode::KeyS) {
            direction.y -= 1.0
        }
        if keys.pressed(KeyCode::KeyA) {
            direction.x -= 1.0
        }
        if keys.pressed(KeyCode::KeyD) {
            direction.x += 1.0
        }
        Self {
            direction: direction,
        }
    }
    pub fn apply_move(self, transform: &mut Mut<'_, Transform>, time: &Time) {
        let speed = 200.0;
        if self.direction != Vec2::ZERO {
            let delta = self.direction.normalize() * speed * time.delta_secs();
            transform.translation.x += delta.x;
            transform.translation.y += delta.y;
        }
    }
}

#[derive(Debug, Component)]
pub struct Player {}
#[derive(Bundle)]
pub struct PlayerBundle {
    player: Player,
    sprite: Sprite,
    transform: Transform,
}

impl PlayerBundle {
    pub fn new(cord: (f32, f32), color: Color) -> Self {
        let (x, y) = cord;
        Self {
            player: Player {},
            sprite: Sprite {
                color: color,
                custom_size: Some(Vec2::splat(50.0)),
                ..default()
            },
            transform: Transform::from_xyz(x, y, 30.0),
        }
    }
    pub fn spawn(command: &mut Commands, color: (u8, u8, u8), cords: (f32, f32)) {
        let (r, g, b) = color;
        command.spawn(PlayerBundle::new(cords, Color::srgb_u8(r, g, b)));
    }
}
