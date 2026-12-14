use rust_tag::models::{self, Network, Action};
use bevy::{prelude::*};




#[tokio::main]
async fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    app.init_resource::<Network>();
    app.add_systems(Startup, spawn_player);
    app.add_systems(Update, move_player);
    app.run();
}

pub fn spawn_player(
    mut command: Commands,
) {
    command.spawn(Camera2d);
    let id = 0;
    PlayerBundle::spawn(&mut command, (255, 0,0), (10., 20.), id);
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
