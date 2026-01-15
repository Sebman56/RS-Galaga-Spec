//  Le premier code de test (Le "Hello Bevy")
// Pour vérifier que tout est bien installé, 
// ouvrez src/main.rs avec votre éditeur (ou nano src/main.rs) 
// et remplacez tout par ce code minimaliste qui crée la fenêtre 800x600 :

use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Galaxian-rs".into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d::default());
    println!("Le moteur Bevy est prêt pour Galaxian !");
}
