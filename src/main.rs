use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

const PLAYER_SPEED: f32 = 5.0;
const HARVEST_RANGE: f32 = 3.0;
const ISLAND_LIMIT: f32 = 24.0;
const SAVE_FILE: &str = "wild_frontier_save.json";

#[cfg_attr(target_os = "android", bevy_main)]
pub fn main() {
    let mut app = App::new();
    app.insert_resource(ClearColor(Color::srgb(0.48, 0.72, 0.82)))
        .insert_resource(SurvivalStats::default())
        .insert_resource(GameMessage::default())
        .insert_resource(CameraDrag::default())
        .insert_resource(PlayerMotion::default())
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "WILD FRONTIER - Offline Island Survival".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, (load_game, setup_world).chain())
        .add_systems(Update, (
            player_movement,
            camera_control,
            animate_character,
            survival_tick,
            handle_actions,
            update_hud,
            autosave_tick,
        ));
    app.run();
}

#[derive(Resource, Clone, Serialize, Deserialize)]
struct SurvivalStats {
    health: f32,
    hunger: f32,
    thirst: f32,
    wood: u32,
    stone: u32,
    berries: u32,
    water: u32,
    campfires: u32,
    shelters: u32,
    player_x: f32,
    player_z: f32,
}
impl Default for SurvivalStats {
    fn default() -> Self {
        Self { health: 100.0, hunger: 100.0, thirst: 100.0, wood: 0, stone: 0,
            berries: 2, water: 2, campfires: 0, shelters: 0, player_x: 0.0, player_z: 5.0 }
    }
}

#[derive(Resource, Default)] struct GameMessage(String);
#[derive(Resource, Default)] struct CameraDrag { last: Option<Vec2>, yaw: f32 }
#[derive(Resource, Default)] struct PlayerMotion(bool);
#[derive(Component)] struct Player;
#[derive(Component)] struct FollowCamera;
#[derive(Component)] struct Hud;
#[derive(Component)] struct CharacterPart { kind: PartKind }
#[derive(Clone, Copy)] enum PartKind { Head, ArmL, ArmR, LegL, LegR }
#[derive(Component)] struct ResourceNode { kind: ResourceKind, amount: u32 }
#[derive(Clone, Copy)] enum ResourceKind { Tree, Rock, Berry, Water }
#[derive(Component)] struct BuiltObject;

fn save_path() -> PathBuf {
    // NativeActivity provides the app-private files directory. Android does not
    // guarantee a useful or writable process working directory.
    #[cfg(target_os = "android")]
    if let Some(path) = bevy::android::ANDROID_APP
        .get()
        .and_then(|app| app.internal_data_path())
    {
        return path.join(SAVE_FILE);
    }

    // Desktop fallback.
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(SAVE_FILE)
}
fn load_game(mut stats: ResMut<SurvivalStats>, mut message: ResMut<GameMessage>) {
    if let Ok(raw) = fs::read_to_string(save_path()) {
        if let Ok(saved) = serde_json::from_str::<SurvivalStats>(&raw) {
            *stats = saved;
            message.0 = "Save loaded. Welcome back!".into();
        }
    }
}
fn save_game(stats: &SurvivalStats, message: &mut GameMessage) {
    match serde_json::to_string_pretty(stats).and_then(|json| {
        fs::write(save_path(), json).map_err(serde_json::Error::io)
    }) {
        Ok(()) => message.0 = "Game saved successfully.".into(),
        Err(_) => message.0 = "Save failed: storage is unavailable.".into(),
    }
}

fn setup_world(
    mut commands: Commands,
    stats: Res<SurvivalStats>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((DirectionalLight { illuminance: 13_000.0, #[cfg(not(target_os = "android"))] shadow_maps_enabled: true, ..default() },
        Transform::from_xyz(-8.0, 14.0, 7.0).looking_at(Vec3::ZERO, Vec3::Y)));
    spawn_box(&mut commands, &mut meshes, &mut materials, Vec3::new(0.0,-1.1,0.0), Vec3::new(150.0,1.0,150.0), Color::srgb(0.10,0.48,0.68));
    spawn_box(&mut commands, &mut meshes, &mut materials, Vec3::new(0.0,-0.15,0.0), Vec3::new(58.0,2.0,58.0), Color::srgb(0.86,0.75,0.48));
    spawn_box(&mut commands, &mut meshes, &mut materials, Vec3::new(0.0,0.45,0.0), Vec3::new(42.0,1.0,42.0), Color::srgb(0.31,0.58,0.30));
    commands.spawn((Mesh3d(meshes.add(Cone::new(8.0,9.0))), MeshMaterial3d(materials.add(Color::srgb(0.48,0.48,0.43))), Transform::from_xyz(8.0,4.6,-7.0)));

    let tree_positions = [Vec3::new(-13.0,1.0,-10.0),Vec3::new(-16.0,1.0,3.0),Vec3::new(-8.0,1.0,14.0),Vec3::new(13.0,1.0,12.0),Vec3::new(17.0,1.0,-3.0),Vec3::new(1.0,1.0,17.0),Vec3::new(-18.0,1.0,-15.0),Vec3::new(18.0,1.0,-15.0)];
    for p in tree_positions {
        commands.spawn((Mesh3d(meshes.add(Cylinder::new(0.35,3.2))),MeshMaterial3d(materials.add(Color::srgb(0.43,0.25,0.12))),Transform::from_translation(p+Vec3::Y*1.6)));
        commands.spawn((Mesh3d(meshes.add(Sphere::new(1.65).mesh().ico(1).unwrap())),MeshMaterial3d(materials.add(Color::srgb(0.16,0.42,0.20))),Transform::from_translation(p+Vec3::Y*3.5).with_scale(Vec3::new(1.5,0.8,1.5))));
        commands.spawn((ResourceNode{kind:ResourceKind::Tree,amount:5},Transform::from_translation(p+Vec3::Y*1.2)));
    }
    let rocks = [Vec3::new(5.0,1.0,5.0),Vec3::new(-5.0,1.0,-4.0),Vec3::new(12.0,1.0,3.0),Vec3::new(-11.0,1.0,9.0)];
    for p in rocks {
        commands.spawn((Mesh3d(meshes.add(Sphere::new(1.0).mesh().ico(1).unwrap())),MeshMaterial3d(materials.add(Color::srgb(0.47,0.48,0.50))),Transform::from_translation(p+Vec3::Y*0.5).with_scale(Vec3::new(1.5,0.9,1.2))));
        commands.spawn((ResourceNode{kind:ResourceKind::Rock,amount:4},Transform::from_translation(p)));
    }
    for p in [Vec3::new(-3.0,1.0,11.0),Vec3::new(7.0,1.0,-12.0),Vec3::new(-15.0,1.0,12.0)] {
        commands.spawn((Mesh3d(meshes.add(Sphere::new(0.45))),MeshMaterial3d(materials.add(Color::srgb(0.82,0.12,0.22))),Transform::from_translation(p+Vec3::Y*0.45)));
        commands.spawn((ResourceNode{kind:ResourceKind::Berry,amount:3},Transform::from_translation(p)));
    }
    commands.spawn((ResourceNode{kind:ResourceKind::Water,amount:999},Transform::from_xyz(0.0,0.0,20.0)));

    let player_pos = Vec3::new(stats.player_x,1.6,stats.player_z);
    commands.spawn((Player,Mesh3d(meshes.add(Capsule3d::new(0.48,0.9))),MeshMaterial3d(materials.add(Color::srgb(0.95,0.48,0.20))),Transform::from_translation(player_pos)));
    let skin = materials.add(Color::srgb(0.88,0.68,0.48));
    for (kind, offset, scale, color) in [
        (PartKind::Head,Vec3::new(0.0,0.95,0.0),Vec3::splat(0.42),Color::srgb(0.88,0.68,0.48)),
        (PartKind::ArmL,Vec3::new(-0.55,0.25,0.0),Vec3::new(0.20,0.55,0.20),Color::srgb(0.95,0.48,0.20)),
        (PartKind::ArmR,Vec3::new(0.55,0.25,0.0),Vec3::new(0.20,0.55,0.20),Color::srgb(0.95,0.48,0.20)),
        (PartKind::LegL,Vec3::new(-0.22,-0.65,0.0),Vec3::new(0.22,0.55,0.22),Color::srgb(0.25,0.28,0.45)),
        (PartKind::LegR,Vec3::new(0.22,-0.65,0.0),Vec3::new(0.22,0.55,0.22),Color::srgb(0.25,0.28,0.45)),
    ] {
        let mat = if matches!(kind,PartKind::Head) { skin.clone() } else { materials.add(color) };
        let mesh = if matches!(kind,PartKind::Head) { meshes.add(Sphere::new(0.42)) } else { meshes.add(Cuboid::new(1.0,1.0,1.0)) };
        commands.spawn((CharacterPart{kind},Mesh3d(mesh),MeshMaterial3d(mat),Transform::from_translation(player_pos+offset).with_scale(scale)));
    }
    commands.spawn((Camera3d::default(),Transform::from_xyz(0.0,8.0,15.0).looking_at(player_pos,Vec3::Y),FollowCamera, #[cfg(target_os = "android")] Msaa::Off));
    commands.spawn((Text::new("WILD FRONTIER — OFFLINE SURVIVAL\nMove: left-side virtual joystick | Drag right side: camera\nHARVEST • CRAFT • BUILD • EAT • DRINK • SAVE\nHealth 100 | Hunger 100 | Thirst 100 | Wood 0 | Stone 0\nTouch zones: lower-right buttons"),TextFont{font_size:FontSize::Px(18.0),..default()},TextColor(Color::srgb(0.08,0.10,0.08)),Node{position_type:PositionType::Absolute,top:Val::Px(14.0),left:Val::Px(14.0),..default()},Hud));
}
fn spawn_box(commands:&mut Commands,meshes:&mut Assets<Mesh>,materials:&mut Assets<StandardMaterial>,pos:Vec3,size:Vec3,color:Color){commands.spawn((Mesh3d(meshes.add(Cuboid::new(size.x,size.y,size.z))),MeshMaterial3d(materials.add(color)),Transform::from_translation(pos)));}

fn player_movement(time:Res<Time>,keys:Res<ButtonInput<KeyCode>>,touches:Res<Touches>,windows:Query<&Window,With<PrimaryWindow>>,mut player:Query<&mut Transform,With<Player>>,mut stats:ResMut<SurvivalStats>,mut motion:ResMut<PlayerMotion>){
    let (ww,wh)=windows.single().map(|w|(w.width(),w.height())).unwrap_or((1280.0,720.0));
    let Ok(mut t)=player.single_mut() else{return}; let mut d=Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW)||keys.pressed(KeyCode::ArrowUp){d.z-=1.0} if keys.pressed(KeyCode::KeyS)||keys.pressed(KeyCode::ArrowDown){d.z+=1.0}
    if keys.pressed(KeyCode::KeyA)||keys.pressed(KeyCode::ArrowLeft){d.x-=1.0} if keys.pressed(KeyCode::KeyD)||keys.pressed(KeyCode::ArrowRight){d.x+=1.0}
    if let Some(touch)=touches.iter().find(|v|v.position().x<ww*0.48){let center=Vec2::new(ww*0.22,wh*0.72);let delta=touch.position()-center;d.x+=(delta.x/105.0).clamp(-1.0,1.0);d.z+=(delta.y/105.0).clamp(-1.0,1.0);}
    motion.0=d.length_squared()>0.02; if motion.0{d=d.normalize();t.translation+=d*PLAYER_SPEED*time.delta_secs();t.translation.x=t.translation.x.clamp(-ISLAND_LIMIT,ISLAND_LIMIT);t.translation.z=t.translation.z.clamp(-ISLAND_LIMIT,ISLAND_LIMIT);t.rotation=Quat::from_rotation_y(d.x.atan2(d.z));}
    stats.player_x=t.translation.x;stats.player_z=t.translation.z;
}
fn camera_control(time:Res<Time>,touches:Res<Touches>,windows:Query<&Window,With<PrimaryWindow>>,player:Query<&Transform,With<Player>>,mut camera:Query<&mut Transform,With<FollowCamera>>,mut drag:ResMut<CameraDrag>){
    let ww=windows.single().map(|w|w.width()).unwrap_or(1280.0);
    let Ok(p)=player.single() else{return}; let Ok(mut c)=camera.single_mut() else{return};
    if let Some(touch)=touches.iter().find(|v|v.position().x>ww*0.48){let pos=touch.position();if let Some(last)=drag.last{let dx=pos.x-last.x;drag.yaw-=dx*0.004;}drag.last=Some(pos);}else{drag.last=None;}
    // Keep the accumulated touch yaw when calculating the follow-camera offset.
    // Previously rotate_around() was immediately overwritten by the fixed offset below.
    let offset=Quat::from_rotation_y(drag.yaw)*Vec3::new(0.0,7.0,10.0);
    let desired=p.translation+offset; c.translation=c.translation.lerp(desired,1.0-(-4.0*time.delta_secs()).exp());c.look_at(p.translation+Vec3::Y*0.7,Vec3::Y);
}
fn animate_character(time:Res<Time>,player:Query<&Transform,With<Player>>,motion:Res<PlayerMotion>,mut parts:Query<(&CharacterPart,&mut Transform)>){let Ok(p)=player.single()else{return};let moving=motion.0;let swing=(time.elapsed_secs()*8.0).sin()*0.55;for(part,mut t)in &mut parts{let off=match part.kind{PartKind::Head=>Vec3::new(0.0,0.95,0.0),PartKind::ArmL=>Vec3::new(-0.55,0.25,0.0),PartKind::ArmR=>Vec3::new(0.55,0.25,0.0),PartKind::LegL=>Vec3::new(-0.22,-0.65,0.0),PartKind::LegR=>Vec3::new(0.22,-0.65,0.0)};let angle=if moving{match part.kind{PartKind::ArmL|PartKind::LegR=>swing,PartKind::ArmR|PartKind::LegL=>-swing,_=>0.0}}else{0.0};t.translation=p.translation+ p.rotation*off;t.rotation=p.rotation*Quat::from_rotation_x(angle);}}
fn survival_tick(time:Res<Time>,mut s:ResMut<SurvivalStats>){let dt=time.delta_secs();s.hunger=(s.hunger-dt*0.10).max(0.0);s.thirst=(s.thirst-dt*0.16).max(0.0);if s.hunger<=0.0||s.thirst<=0.0{s.health=(s.health-dt*1.0).max(0.0);}}

fn handle_actions(keys:Res<ButtonInput<KeyCode>>,touches:Res<Touches>,windows:Query<&Window,With<PrimaryWindow>>,mut s:ResMut<SurvivalStats>,player:Query<&Transform,With<Player>>,mut nodes:Query<(Entity,&Transform,&mut ResourceNode)>,mut commands:Commands,mut meshes:ResMut<Assets<Mesh>>,mut materials:ResMut<Assets<StandardMaterial>>,mut message:ResMut<GameMessage>){
    let (ww,wh)=windows.single().map(|w|(w.width(),w.height())).unwrap_or((1280.0,720.0));
    let mut action=None;
    if keys.just_pressed(KeyCode::KeyE){action=Some(0)} if keys.just_pressed(KeyCode::KeyC){action=Some(1)} if keys.just_pressed(KeyCode::KeyB){action=Some(2)} if keys.just_pressed(KeyCode::KeyF){action=Some(3)} if keys.just_pressed(KeyCode::KeyG){action=Some(4)} if keys.just_pressed(KeyCode::F5){action=Some(5)}
    if let Some(touch)=touches.iter_just_pressed().find(|v|v.position().x>ww*0.55){let pos=touch.position();action=Some(if pos.y>wh*0.78{if pos.x<ww*0.70{0}else if pos.x<ww*0.83{1}else{2}}else if pos.y>wh*0.58{if pos.x<ww*0.70{3}else if pos.x<ww*0.83{4}else{5}}else{0});}
    let Some(a)=action else{return}; let Ok(p)=player.single()else{return};
    match a{
        0=>{let nearest=nodes.iter_mut().filter(|(_,t,n)|n.amount>0&&t.translation.distance(p.translation)<=HARVEST_RANGE&& !matches!(n.kind,ResourceKind::Water)).min_by(|a,b|a.1.translation.distance(p.translation).total_cmp(&b.1.translation.distance(p.translation))).map(|(e,_,_)|e);if let Some(e)=nearest{if let Ok((_,_,mut n))=nodes.get_mut(e){match n.kind{ResourceKind::Tree=>s.wood+=1,ResourceKind::Rock=>s.stone+=1,ResourceKind::Berry=>s.berries+=1,ResourceKind::Water=>{}}n.amount-=1;if n.amount==0{commands.entity(e).despawn();}message.0="Resource collected.".into();}}else{message.0="No resource nearby. Move closer.".into();}},
        1=>{if s.wood>=3&&s.stone>=2{s.wood-=3;s.stone-=2;s.campfires+=1;spawn_box(&mut commands,&mut meshes,&mut materials,p.translation+Vec3::new(1.4,0.35,0.0),Vec3::new(0.8,0.7,0.8),Color::srgb(0.95,0.32,0.08));message.0="Crafted a campfire (3 wood, 2 stone).".into();}else{message.0="Campfire needs 3 wood + 2 stone.".into();}},
        2=>{if s.wood>=8&&s.stone>=3{s.wood-=8;s.stone-=3;s.shelters+=1;let at=p.translation+Vec3::new(2.5,0.0,0.0);let wood=materials.add(Color::srgb(0.43,0.25,0.12));for(offset,size)in[(Vec3::new(0.0,1.0,0.0),Vec3::new(4.0,0.2,4.0)),(Vec3::new(0.0,2.0,-1.9),Vec3::new(4.0,2.0,0.2)),(Vec3::new(-1.9,2.0,0.0),Vec3::new(0.2,2.0,4.0)),(Vec3::new(1.9,2.0,0.0),Vec3::new(0.2,2.0,4.0)),(Vec3::new(0.0,3.0,0.0),Vec3::new(4.5,0.2,4.5))]{commands.spawn((BuiltObject,Mesh3d(meshes.add(Cuboid::new(size.x,size.y,size.z))),MeshMaterial3d(wood.clone()),Transform::from_translation(at+offset)));}message.0="Shelter built (8 wood, 3 stone).".into();}else{message.0="Shelter needs 8 wood + 3 stone.".into();}},
        3=>{if s.berries>0{s.berries-=1;s.hunger=(s.hunger+25.0).min(100.0);message.0="You ate berries.".into();}else{message.0="No berries. Harvest red bushes.".into();}},
        4=>{if s.water>0{s.water-=1;s.thirst=(s.thirst+35.0).min(100.0);message.0="You drank fresh water.".into();}else{message.0="No water left in your bottle.".into();}},
        5=>save_game(&s,&mut message),_=>{}
    }
}
fn autosave_tick(time:Res<Time>,mut timer:Local<f32>,s:Res<SurvivalStats>,mut msg:ResMut<GameMessage>){*timer+=time.delta_secs();if *timer>=60.0{*timer=0.0;let result=serde_json::to_string_pretty(&*s).map_err(|e|e.to_string()).and_then(|raw|fs::write(save_path(),raw).map_err(|e|e.to_string()));msg.0=if result.is_ok(){"Autosaved.".into()}else{"Autosave failed: storage is unavailable.".into()};}}
fn update_hud(s:Res<SurvivalStats>,msg:Res<GameMessage>,mut hud:Query<&mut Text,With<Hud>>){if !s.is_changed()&&!msg.is_changed(){return}let Ok(mut t)=hud.single_mut()else{return};t.0=format!("WILD FRONTIER — OFFLINE SURVIVAL\nMove: left joystick | Drag right side: camera\nE Harvest | C Craft campfire | B Build shelter | F Eat | G Drink | F5 Save\nHealth {:.0} | Hunger {:.0} | Thirst {:.0}\nWood {} | Stone {} | Berries {} | Water {} | Campfires {} | Shelters {}\n{}\nTouch: right-bottom action zones (Harvest / Craft / Build / Eat / Drink / Save)",s.health,s.hunger,s.thirst,s.wood,s.stone,s.berries,s.water,s.campfires,s.shelters,msg.0);}
