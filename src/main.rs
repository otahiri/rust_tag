
use std::collections::HashMap;

use bevy::{prelude::*};

#[derive(Debug)]
struct Move {
    direction: Vec2
}

impl Move {
    pub fn new(keys: &Res<ButtonInput<KeyCode>>) -> Self{
        let mut direction = Vec2::ZERO;

        if keys.pressed(KeyCode::KeyW) { direction.y += 1.0}
        if keys.pressed(KeyCode::KeyS) { direction.y -= 1.0}
        if keys.pressed(KeyCode::KeyA) { direction.x -= 1.0}
        if keys.pressed(KeyCode::KeyD) { direction.x += 1.0}
        Self {direction: direction}
    }
    pub fn apply_move(self, transform: &mut Mut<'_, Transform>, time: &Time){
        let speed = 200.0;
        if self.direction != Vec2::ZERO{
        let delta = self.direction.normalize() * speed * time.delta_secs() ;
            transform.translation.x += delta.x;
            transform.translation.y += delta.y;
        }
    }
    
}


#[derive(Debug, Component)]
struct Player {}
#[derive(Bundle)]
struct PlayerBundle {
    player: Player,
    sprite: Sprite,
    transform: Transform,
}

impl PlayerBundle {
    pub fn new(x: f32, y: f32, color: Color) -> Self {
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
}

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    app.add_systems(Startup, spawn_player);
    app.add_systems(Update, move_player);
    app.run();
}

pub fn spawn_player(
    mut command: Commands,
) {
    command.spawn(Camera2d);
    command.spawn(PlayerBundle::new(10., 30., Color::srgb_u8(255, 0, 0)));
}

fn move_player(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<&mut Transform, With<Player>>
    ) {
    for mut transform in &mut query {
        let current_move: Move = Move::new(&keys);
        current_move.apply_move(&mut transform, &time);
    }
}
