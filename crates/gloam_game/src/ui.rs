//! UI framework: screens, the command queue, buttons, rebuild-on-change, input mapping.
//!
//! The game is turn-based, so each screen is rebuilt from the authoritative state whenever
//! something changes (`Ui::dirty`). Buttons carry a [`UiAct`]; activating one queues it, and
//! `process_acts` applies it — game rules are only ever executed by `gloam_core`.

use crate::gesture::{self, DragGuard, MapCam};
use crate::layout::Layout;
use crate::persist::{self, Settings};
use crate::sound::Audio;
use crate::theme::*;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::{InteractionDisabled, Pressed};
use bevy::ui_widgets::{Activate, Button};
use bevy::window::{AppLifecycle, PrimaryWindow, WindowMode};
use gloam_assets::audio::{Sfx, Track};
use gloam_core::Game;
use gloam_core::combat::CombatAction;
use gloam_core::dungeon::{Dir, Pos};
use gloam_core::game::Difficulty;
use gloam_core::game::{Action, Event, InvSlot, Phase};
use gloam_core::hero::Archetype;
use gloam_core::stats::Ability;
use std::collections::VecDeque;

#[derive(States, Default, Clone, Copy, Eq, PartialEq, Hash, Debug)]
pub enum Screen {
    #[default]
    Menu,
    Create,
    Play,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modal {
    #[default]
    None,
    Inventory,
    Crew,
    Pause,
    Settings,
    Help,
    Log,
}

/// Inventory screen tab (touch layout shows one pane at a time).
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum InvTab {
    #[default]
    Items,
    Sheet,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum InvFilter {
    #[default]
    All,
    Weapons,
    Armor,
    Sigils,
    Cyber,
    Gear,
}

/// Combat action tabs on the touch layout.
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CombatTab {
    #[default]
    Attack,
    Sigils,
    Items,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShopTab {
    #[default]
    Buy,
    Sell,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuPage {
    #[default]
    Main,
    Settings,
    Help,
    Credits,
    Records,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SettingAct {
    Music(f32),
    Sfx(f32),
    Scale(f32),
    TextScale(f32),
    Readable,
    Shake,
    Flash,
    Dpad,
    FastCombat,
    Fullscreen,
    ReduceMotion,
    ShowRolls,
    Tips,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CreateAct {
    PartySize(usize),
    Reroll(usize),
    Look(usize),
    Name(usize),
    Swap(usize, Ability),
    Focus(usize),
    Difficulty,
    FixedArmor,
    Exploding,
    Crits,
    Start,
    /// Back: previous creation step, or leave creation from the first step.
    Back,
    /// Touch creation flow: go to a step (0 = crew & rules, 1..=n = hero n, n+1 = review).
    Step(usize),
    SetArchetype(usize, Archetype),
    SetDifficulty(Difficulty),
    /// On-screen keyboard for name entry.
    OpenKeys(usize),
    Key(char),
    Backspace,
    ClearName,
    CloseKeys,
}

#[derive(Component, Clone, Debug)]
pub enum UiAct {
    Game(Action),
    NewGame,
    Continue,
    ToMenu,
    Quit,
    Modal(Modal),
    Menu(MenuPage),
    Target(usize),
    ToggleMighty,
    InvHero(usize),
    InvSelect(Option<InvSlot>),
    ShopHero(usize),
    HelpPage(usize),
    Set(SettingAct),
    Create(CreateAct),
    Recruit,
    Abandon,
    DismissTip,
    /// Android back / Escape: close the topmost thing.
    Back,
    /// Ask for confirmation before running the inner action.
    Ask(String, Box<UiAct>),
    ConfirmYes,
    ConfirmNo,
    /// Tap-to-move to an explored tile.
    GoTo(Pos),
    MapRecenter,
    MapZoom(f32),
    InvTab(InvTab),
    InvFilter(InvFilter),
    CombatTab(CombatTab),
    ShopTab(ShopTab),
}

#[derive(Resource, Default)]
pub struct Session {
    pub game: Option<Game>,
}

#[derive(Resource, Default)]
pub struct Ui {
    pub dirty: bool,
    pub modal: Modal,
    pub menu: MenuPage,
    pub target: usize,
    pub mighty: bool,
    pub inv_hero: usize,
    pub inv_sel: Option<InvSlot>,
    pub shop_hero: usize,
    pub help_page: usize,
    pub tip: Option<(String, String)>,
    pub confirm: Option<(String, UiAct)>,
    pub inv_tab: InvTab,
    pub inv_filter: InvFilter,
    pub combat_tab: CombatTab,
    pub shop_tab: ShopTab,
    /// Tap-to-move route being walked.
    pub route: VecDeque<Dir>,
    /// Presentation events from the last action, consumed by the FX layer after rebuild.
    pub fx: Vec<Event>,
    /// Recording finished runs only once.
    pub recorded: bool,
}

#[derive(Resource, Default)]
pub struct Pending(pub Vec<UiAct>);

/// Root of the currently built screen; despawned on rebuild.
#[derive(Component)]
pub struct UiRoot;

// ---- Buttons ------------------------------------------------------------------------------------

/// Spawn a labelled button. `hint` adds a second, smaller line.
pub fn button(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    label: impl AsRef<str>,
    hint: Option<&str>,
    act: UiAct,
    kind: BtnKind,
    enabled: bool,
) -> Entity {
    button_sel(p, fonts, label, hint, act, kind, enabled, false)
}

#[allow(clippy::too_many_arguments)]
pub fn button_sel(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    label: impl AsRef<str>,
    hint: Option<&str>,
    act: UiAct,
    kind: BtnKind,
    enabled: bool,
    selected: bool,
) -> Entity {
    let btn = Btn {
        kind,
        enabled,
        selected,
    };
    let (bg, border, fg) = btn.colors(false, false);
    let mut e = p.spawn((
        Button,
        Hovered::default(),
        btn,
        act,
        Node {
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Stretch,
            min_height: px(touch()),
            flex_shrink: 0.0,
            padding: UiRect::axes(px(10), px(3)),
            border: UiRect::all(px(1)),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor::all(border),
    ));
    if !enabled {
        e.insert(InteractionDisabled);
    }
    let label = label.as_ref().to_string();
    let hint = hint.filter(|h| !h.is_empty()).map(|h| h.to_string());
    e.with_children(|b| {
        b.spawn((text(fonts, &label, BODY, fg), BtnLabel));
        if let Some(h) = hint {
            b.spawn(text(fonts, h, SMALL, if enabled { SHADE } else { DIM }));
        }
    });
    e.id()
}

/// Small square icon button (used for compact toolbars).
pub fn icon_button(
    p: &mut ChildSpawnerCommands,
    fonts: &Fonts,
    label: &str,
    act: UiAct,
    enabled: bool,
) -> Entity {
    let btn = Btn {
        kind: BtnKind::Quiet,
        enabled,
        selected: false,
    };
    let (bg, border, fg) = btn.colors(false, false);
    let mut e = p.spawn((
        Button,
        Hovered::default(),
        btn,
        act,
        Node {
            min_width: px(touch()),
            min_height: px(touch()),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: UiRect::axes(px(8), px(2)),
            border: UiRect::all(px(1)),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor::all(border),
    ));
    if !enabled {
        e.insert(InteractionDisabled);
    }
    e.with_child((text(fonts, label, BODY, fg), BtnLabel));
    e.id()
}

#[derive(Component)]
pub struct BtnLabel;

#[allow(clippy::type_complexity)]
fn style_buttons(
    mut removed: RemovedComponents<Pressed>,
    mut q: Query<(
        Entity,
        Ref<Btn>,
        Ref<Hovered>,
        Option<Ref<Pressed>>,
        &mut BackgroundColor,
        &mut BorderColor,
        &Children,
    )>,
    mut labels: Query<&mut TextColor, With<BtnLabel>>,
) {
    let released: Vec<Entity> = removed.read().collect();
    for (e, btn, hov, pressed, mut bg, mut bc, children) in &mut q {
        let changed = btn.is_changed()
            || hov.is_changed()
            || pressed.as_ref().is_some_and(|p| p.is_added())
            || released.contains(&e);
        if !changed {
            continue;
        }
        let (b, c, f) = btn.colors(hov.get(), pressed.is_some());
        bg.0 = b;
        bc.set_all(c);
        for ch in children.iter() {
            if let Ok(mut t) = labels.get_mut(ch) {
                t.0 = f;
            }
        }
    }
}

fn on_activate(
    ev: On<Activate>,
    acts: Query<&UiAct>,
    mut pending: ResMut<Pending>,
    mut audio: ResMut<Audio>,
    mut guard: ResMut<DragGuard>,
    time: Res<Time>,
) {
    if let Ok(a) = acts.get(ev.entity) {
        // A drag (scroll/pan) or a pinch must never act as a tap.
        if guard.swallow(time.elapsed_secs()) {
            return;
        }
        pending.0.push(a.clone());
        audio.play(Sfx::Click);
    }
}

// ---- Command processing ------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
fn process_acts(
    mut pending: ResMut<Pending>,
    mut session: ResMut<Session>,
    mut ui: ResMut<Ui>,
    mut settings: ResMut<Settings>,
    mut creation: ResMut<crate::create::Creation>,
    mut next: ResMut<NextState<Screen>>,
    mut audio: ResMut<Audio>,
    mut exit: MessageWriter<AppExit>,
    state: Res<State<Screen>>,
    mut cam: ResMut<MapCam>,
) {
    if pending.0.is_empty() {
        return;
    }
    let mut acts: VecDeque<UiAct> = std::mem::take(&mut pending.0).into();
    while let Some(act) = acts.pop_front() {
        ui.dirty = true;
        match act {
            UiAct::Game(action) => {
                let Some(game) = session.game.as_mut() else {
                    continue;
                };
                ui.confirm = None;
                if !matches!(action, Action::Move(_)) {
                    ui.route.clear();
                }
                let was_combat = matches!(game.phase, Phase::Combat(_));
                ui.inv_sel = None;
                game.apply(action);
                let events = game.drain_events();
                for e in &events {
                    if let Some(s) = sfx_for(e) {
                        audio.play(s);
                    }
                }
                ui.fx.extend(events);
                if !matches!(game.phase, Phase::Combat(_)) || !was_combat {
                    ui.mighty = false;
                }
                if let Phase::Combat(c) = &game.phase
                    && !c.enemies.get(ui.target).is_some_and(|e| e.alive())
                {
                    ui.target = c.first_living().unwrap_or(0);
                }
                persist::save_game(game);
                record_if_finished(game, &mut ui);
            }
            UiAct::NewGame => {
                *creation = crate::create::Creation::new(false);
                next.set(Screen::Create);
            }
            UiAct::Continue => {
                if let Some(g) = persist::load_game() {
                    session.game = Some(g);
                    ui.modal = Modal::None;
                    ui.recorded = false;
                    next.set(Screen::Play);
                }
            }
            UiAct::Recruit => {
                let taken: Vec<String> = session
                    .game
                    .as_ref()
                    .map(|g| g.heroes.iter().map(|h| h.name.clone()).collect())
                    .unwrap_or_default();
                *creation = crate::create::Creation::new(true);
                creation.avoid_names(&taken);
                next.set(Screen::Create);
            }
            UiAct::Abandon => {
                if let Some(g) = session.game.take()
                    && !ui.recorded
                {
                    persist::add_record(make_record(&g, "Abandoned"));
                }
                persist::delete_save();
                ui.modal = Modal::None;
                ui.menu = MenuPage::Main;
                next.set(Screen::Menu);
            }
            UiAct::ToMenu => {
                if let Some(g) = &session.game {
                    persist::save_game(g);
                }
                session.game = None;
                ui.modal = Modal::None;
                ui.menu = MenuPage::Main;
                next.set(Screen::Menu);
            }
            UiAct::Quit => {
                if let Some(g) = &session.game {
                    persist::save_game(g);
                }
                exit.write(AppExit::Success);
            }
            UiAct::Modal(m) => {
                audio.play(if m == Modal::None {
                    Sfx::UiBack
                } else {
                    Sfx::UiOpen
                });
                ui.modal = m;
                if matches!(m, Modal::Inventory | Modal::Crew) {
                    ui.inv_tab = if m == Modal::Crew {
                        InvTab::Sheet
                    } else {
                        InvTab::Items
                    };
                    let leader = session.game.as_ref().map(|g| g.leader_index()).unwrap_or(0);
                    ui.inv_hero = leader;
                    ui.inv_sel = None;
                }
            }
            UiAct::Menu(p) => ui.menu = p,
            UiAct::Target(t) => ui.target = t,
            UiAct::ToggleMighty => ui.mighty = !ui.mighty,
            UiAct::InvHero(h) => {
                ui.inv_hero = h;
                ui.inv_sel = None;
            }
            UiAct::InvSelect(s) => ui.inv_sel = s,
            UiAct::ShopHero(h) => ui.shop_hero = h,
            UiAct::HelpPage(p) => ui.help_page = p,
            UiAct::Set(s) => {
                match s {
                    SettingAct::Music(d) => settings.music = (settings.music + d).clamp(0.0, 1.0),
                    SettingAct::Sfx(d) => settings.sfx = (settings.sfx + d).clamp(0.0, 1.0),
                    SettingAct::Scale(d) => {
                        settings.ui_scale = (settings.ui_scale + d).clamp(0.8, 1.5)
                    }
                    SettingAct::TextScale(d) => {
                        settings.text_scale = ((settings.text_scale + d) * 10.0).round() / 10.0;
                        settings.text_scale = settings.text_scale.clamp(0.8, 1.6);
                    }
                    SettingAct::Readable => settings.readable_font = !settings.readable_font,
                    SettingAct::Shake => settings.screen_shake = !settings.screen_shake,
                    SettingAct::Flash => settings.reduce_flash = !settings.reduce_flash,
                    SettingAct::Dpad => settings.dpad = !settings.dpad,
                    SettingAct::FastCombat => settings.fast_combat = !settings.fast_combat,
                    SettingAct::Fullscreen => settings.fullscreen = !settings.fullscreen,
                    SettingAct::ReduceMotion => settings.reduce_motion = !settings.reduce_motion,
                    SettingAct::ShowRolls => settings.show_rolls = !settings.show_rolls,
                    SettingAct::Tips => {
                        settings.tips = !settings.tips;
                        if settings.tips {
                            settings.seen_tips.clear();
                        }
                    }
                }
                settings.save();
            }
            UiAct::Create(c) => {
                if let Some(start) = creation.apply(c) {
                    match start {
                        crate::create::CreateOutcome::Back => {
                            if creation.recruit {
                                next.set(Screen::Play);
                            } else {
                                next.set(Screen::Menu);
                            }
                        }
                        crate::create::CreateOutcome::NewGame(game) => {
                            persist::save_game(&game);
                            session.game = Some(*game);
                            ui.recorded = false;
                            ui.modal = Modal::None;
                            next.set(Screen::Play);
                        }
                        crate::create::CreateOutcome::Recruit(hero) => {
                            if let Some(g) = session.game.as_mut() {
                                g.apply(Action::Recruit(hero));
                                g.drain_events();
                                persist::save_game(g);
                            }
                            next.set(Screen::Play);
                        }
                    }
                }
            }
            UiAct::DismissTip => {
                if let Some((id, _)) = ui.tip.take() {
                    settings.seen_tips.push(id);
                    settings.save();
                }
            }
            UiAct::Back => {
                if ui.confirm.is_some() {
                    ui.confirm = None;
                } else {
                    match *state.get() {
                        Screen::Menu => {
                            if ui.menu != MenuPage::Main {
                                ui.menu = MenuPage::Main;
                            }
                        }
                        Screen::Create => acts.push_back(UiAct::Create(CreateAct::Back)),
                        Screen::Play => {
                            ui.modal = match ui.modal {
                                Modal::None => Modal::Pause,
                                Modal::Settings | Modal::Help => Modal::Pause,
                                Modal::Inventory if ui.inv_sel.is_some() => {
                                    ui.inv_sel = None;
                                    Modal::Inventory
                                }
                                _ => Modal::None,
                            };
                        }
                    }
                }
            }
            UiAct::Ask(msg, inner) => ui.confirm = Some((msg, *inner)),
            UiAct::ConfirmYes => {
                if let Some((_, inner)) = ui.confirm.take() {
                    acts.push_back(inner);
                }
            }
            UiAct::ConfirmNo => ui.confirm = None,
            UiAct::GoTo(to) => {
                if let Some(g) = session.game.as_ref()
                    && matches!(g.phase, Phase::Exploring)
                {
                    ui.route = gesture::plan_walk(g, to).into();
                    // Take the first step now; `route_step` walks the rest.
                    if let Some(d) = ui.route.pop_front() {
                        acts.push_back(UiAct::Game(Action::Move(d)));
                    }
                }
            }
            UiAct::MapRecenter => cam.recenter(),
            UiAct::MapZoom(k) => cam.zoom_by(k),
            UiAct::InvTab(t) => ui.inv_tab = t,
            UiAct::InvFilter(f) => ui.inv_filter = f,
            UiAct::CombatTab(t) => ui.combat_tab = t,
            UiAct::ShopTab(t) => ui.shop_tab = t,
        }
    }
}

pub fn make_record(g: &Game, outcome: &str) -> persist::Record {
    persist::Record {
        party: g
            .heroes
            .iter()
            .map(|h| format!("{} (Lv {})", h.name, h.level))
            .collect::<Vec<_>>()
            .join(", "),
        depth: g.dungeon.depth,
        bosses: g.stats.bosses.len() as u32,
        kills: g.stats.kills,
        scrip: g.stats.scrip_earned,
        outcome: outcome.into(),
    }
}

fn record_if_finished(g: &Game, ui: &mut Ui) {
    if ui.recorded {
        return;
    }
    let outcome = match g.phase {
        Phase::GameOver => "Fell in the dark",
        Phase::Ended(gloam_core::game::Ending::Severed) => "Severed the Tap",
        Phase::Ended(gloam_core::game::Ending::Claimed) => "Claimed the Heartwell",
        _ => return,
    };
    persist::add_record(make_record(g, outcome));
    ui.recorded = true;
}

pub fn sfx_for(e: &Event) -> Option<Sfx> {
    Some(match e {
        Event::CombatStart => Sfx::Dice,
        Event::Victory => Sfx::Victory,
        Event::Defeat => Sfx::Defeat,
        Event::Miss { .. } => Sfx::Miss,
        Event::EnemyHurt { .. } => Sfx::Hit,
        Event::EnemyDied { .. } => Sfx::EnemyDie,
        Event::HeroHurt { .. } => Sfx::HeroHurt,
        Event::HeroDodged { .. } => Sfx::Miss,
        Event::HeroHealed { .. } => Sfx::Heal,
        Event::HeroDied { .. } => Sfx::HeroDie,
        Event::Sigil => Sfx::Spell,
        Event::Drink => Sfx::Heal,
        Event::DoorOpened => Sfx::DoorOpen,
        Event::DoorLocked => Sfx::DoorLocked,
        Event::Unlocked => Sfx::Unlock,
        Event::Trap => Sfx::Trap,
        Event::Loot => Sfx::Coin,
        Event::LevelUp => Sfx::LevelUp,
        Event::Step => Sfx::Step,
        Event::BossReveal => Sfx::BossReveal,
        Event::Ending => Sfx::Victory,
        Event::Test { .. } => return None,
    })
}

// ---- Global input ------------------------------------------------------------------------------

/// Keyboard shortcuts map onto the same `UiAct`s as buttons (and Android "back" onto Escape).
fn keyboard(
    mut keys: MessageReader<KeyboardInput>,
    state: Res<State<Screen>>,
    session: Res<Session>,
    ui: Res<Ui>,
    mut pending: ResMut<Pending>,
    mut creation: ResMut<crate::create::Creation>,
) {
    for k in keys.read() {
        if !k.state.is_pressed() {
            continue;
        }
        // Android Back arrives as a *logical* `BrowserBack` (winit leaves its physical key unidentified).
        let back = matches!(k.key_code, KeyCode::Escape | KeyCode::BrowserBack)
            || matches!(k.logical_key, Key::BrowserBack);
        if back && !matches!(*state.get(), Screen::Create) {
            pending.0.push(UiAct::Back);
            continue;
        }
        match *state.get() {
            Screen::Create => {
                if creation.typing(&k.logical_key) {
                    pending.0.push(UiAct::Modal(Modal::None)); // forces a redraw
                } else if back {
                    pending.0.push(UiAct::Back);
                }
            }
            Screen::Menu => {}
            Screen::Play => {
                if ui.modal != Modal::None || ui.confirm.is_some() {
                    continue;
                }
                let Some(g) = &session.game else { continue };
                if let Some(a) = play_shortcut(g, &ui, k) {
                    pending.0.push(a);
                }
            }
        }
    }
}

fn play_shortcut(g: &Game, ui: &Ui, k: &KeyboardInput) -> Option<UiAct> {
    let digit = match &k.logical_key {
        Key::Character(c) => c.chars().next().and_then(|c| c.to_digit(10)),
        _ => None,
    };
    match k.key_code {
        KeyCode::KeyI => return Some(UiAct::Modal(Modal::Inventory)),
        KeyCode::KeyL => return Some(UiAct::Modal(Modal::Log)),
        _ => {}
    }
    match &g.phase {
        Phase::Exploring => {
            let dir = match k.key_code {
                KeyCode::ArrowUp | KeyCode::KeyW => Dir::N,
                KeyCode::ArrowRight | KeyCode::KeyD => Dir::E,
                KeyCode::ArrowDown | KeyCode::KeyS => Dir::S,
                KeyCode::ArrowLeft | KeyCode::KeyA => Dir::W,
                KeyCode::KeyE => return Some(UiAct::Game(Action::Interact)),
                KeyCode::KeyF => return Some(UiAct::Game(Action::Search)),
                _ => return None,
            };
            Some(UiAct::Game(Action::Move(dir)))
        }
        Phase::Scene(_) => {
            let choices = g.scene_choices();
            let d = digit? as usize;
            let c = if d == 0 {
                choices.iter().find(|c| c.code == 0)
            } else {
                choices.get(d - 1)
            }?;
            c.enabled.then_some(UiAct::Game(Action::Choose(c.code)))
        }
        Phase::Combat(c) => {
            if c.result.is_some() {
                return matches!(k.key_code, KeyCode::Enter | KeyCode::Space)
                    .then_some(UiAct::Game(Action::Combat(CombatAction::Continue)));
            }
            let gloam_core::combat::Turn::Hero(h) = c.turn else {
                return None;
            };
            match k.key_code {
                KeyCode::Tab => {
                    let living: Vec<usize> = c.living().map(|(i, _)| i).collect();
                    let pos = living
                        .iter()
                        .position(|i| *i == ui.target)
                        .map(|p| (p + 1) % living.len().max(1))
                        .unwrap_or(0);
                    return living.get(pos).map(|t| UiAct::Target(*t));
                }
                KeyCode::KeyM => return Some(UiAct::ToggleMighty),
                KeyCode::KeyK => {
                    return Some(UiAct::Game(Action::Combat(CombatAction::ToggleLuck)));
                }
                KeyCode::KeyX => return Some(UiAct::Game(Action::Combat(CombatAction::Escape))),
                _ => {}
            }
            let d = digit? as usize;
            if d >= 1 && d <= g.heroes[h].weapons.len() {
                return Some(UiAct::Game(Action::Combat(CombatAction::Attack {
                    weapon: d - 1,
                    target: ui.target,
                    mighty: ui.mighty,
                })));
            }
            None
        }
        Phase::LevelUp(_) | Phase::Victory | Phase::Shop(_) => {
            matches!(k.key_code, KeyCode::Enter).then_some(UiAct::Game(Action::Continue))
        }
        _ => None,
    }
}

// ---- Window, scale, lifecycle ----------------------------------------------------------------

/// Push accessibility settings into the theme (text size, font) and redraw when they change.
fn apply_accessibility(settings: Res<Settings>, mut ui: ResMut<Ui>) {
    if settings.is_changed() {
        crate::theme::set_text_scale(settings.text_scale);
        crate::theme::set_readable(settings.readable_font);
        ui.dirty = true;
    }
}

fn apply_window_mode(
    settings: Res<Settings>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if !settings.is_changed() || cfg!(target_os = "android") {
        return;
    }
    if let Ok(mut w) = windows.single_mut() {
        let want = if settings.fullscreen {
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        } else {
            WindowMode::Windowed
        };
        if w.mode != want {
            w.mode = want;
        }
    }
}

/// Android may kill a backgrounded app: save on suspend, pause music, redraw on resume.
fn lifecycle(
    mut events: MessageReader<AppLifecycle>,
    session: Res<Session>,
    sinks: Query<&bevy::audio::AudioSink>,
    mut ui: ResMut<Ui>,
) {
    for e in events.read() {
        match e {
            AppLifecycle::WillSuspend | AppLifecycle::Suspended => {
                if let Some(g) = &session.game {
                    persist::save_game(g);
                }
                crate::sound::set_paused(&sinks, true);
            }
            AppLifecycle::WillResume | AppLifecycle::Running => {
                crate::sound::set_paused(&sinks, false);
                ui.dirty = true;
            }
            AppLifecycle::Idle => {}
        }
    }
}

fn choose_music(state: Res<State<Screen>>, session: Res<Session>, mut audio: ResMut<Audio>) {
    let want = match (*state.get(), session.game.as_ref().map(|g| &g.phase)) {
        (Screen::Play, Some(Phase::Combat(c))) if c.result.is_none() => {
            if c.has_boss() {
                Track::Boss
            } else {
                Track::Combat
            }
        }
        (Screen::Play, _) => match session.game.as_ref().map(|g| g.dungeon.depth) {
            Some(1) => Track::Sump,
            Some(2) => Track::Foundry,
            Some(3) => Track::Archive,
            Some(4) => Track::Cathedral,
            Some(_) => Track::Heartwell,
            None => Track::Explore,
        },
        _ => Track::Menu,
    };
    if audio.want != Some(want) {
        audio.want = Some(want);
    }
}

fn mark_dirty(mut ui: ResMut<Ui>) {
    ui.dirty = true;
}

fn on_resize(mut ev: MessageReader<bevy::window::WindowResized>, mut ui: ResMut<Ui>) {
    if ev.read().count() > 0 {
        ui.dirty = true;
    }
}

pub fn clear_root(commands: &mut Commands, roots: &Query<Entity, With<UiRoot>>) {
    for e in roots {
        commands.entity(e).despawn();
    }
}

/// Full-screen root node for a screen.
pub fn root_node() -> impl Bundle {
    (
        UiRoot,
        Node {
            width: percent(100),
            height: percent(100),
            // Root cause of the v1.1.0 Android landscape defect: with the default `min-height:auto`
            // a flex item grows to its content, so a screen taller than the viewport made the whole
            // UI taller than the window and pushed controls off-screen with nothing to scroll.
            // Every full-screen container must be allowed to shrink to the viewport.
            min_width: px(0),
            min_height: px(0),
            flex_direction: FlexDirection::Column,
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(BG),
    )
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<Screen>()
            .init_resource::<Session>()
            .init_resource::<Ui>()
            .init_resource::<Pending>()
            .insert_resource(crate::create::Creation::new(false))
            .add_observer(on_activate)
            .add_observer(crate::gesture::on_drag)
            .add_observer(crate::gesture::on_press)
            .init_resource::<DragGuard>()
            .init_resource::<MapCam>()
            .init_resource::<Layout>()
            .add_systems(OnEnter(Screen::Menu), mark_dirty)
            .add_systems(OnEnter(Screen::Create), mark_dirty)
            .add_systems(OnEnter(Screen::Play), mark_dirty)
            .add_systems(
                Update,
                (
                    keyboard,
                    process_acts,
                    on_resize,
                    choose_music,
                    lifecycle,
                    crate::layout::update_layout,
                    apply_accessibility,
                    crate::gesture::route_step,
                    crate::gesture::zoom_input,
                    crate::gesture::apply_map_cam,
                    apply_window_mode,
                    crate::menu::rebuild_menu.run_if(in_state(Screen::Menu)),
                    crate::create::rebuild_create.run_if(in_state(Screen::Create)),
                    crate::play::rebuild_play.run_if(in_state(Screen::Play)),
                    style_buttons,
                )
                    .chain(),
            );
    }
}
