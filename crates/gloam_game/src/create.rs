//! Character creation (and recruiting a new adventurer after a wipe).
//!
//! Two presentations share one [`Creation`] state:
//! * stepped (phones, portrait and short landscape): Crew -> Hero 1..n -> Review, one step per page,
//!   Back/Next pinned at the bottom, an on-screen keyboard for names;
//! * wide (desktop): the original single page with one card per hero.

use crate::gfx::{Sprite, SpriteCache};
use crate::layout::Layout;
use crate::theme::*;
use crate::ui::*;
use bevy::input::keyboard::Key;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::InteractionDisabled;
use bevy::ui_widgets::{Button, ScrollArea};
use gloam_core::Game;
use gloam_core::game::{Difficulty, RuleOptions};
use gloam_core::hero::{Archetype, Hero, STARTING_NAMES};
use gloam_core::rng::Rng;
use gloam_core::stats::Ability;

/// Longest allowed hero name, in characters.
pub const NAME_MAX: usize = 16;
/// Sentinel sent through `CreateAct::Key` by the keyboard's Shift key.
pub const SHIFT_KEY: char = '\u{1}';

#[derive(Resource)]
pub struct Creation {
    rng: Rng,
    pub heroes: Vec<Hero>,
    pub archetypes: Vec<Archetype>,
    pub swap_pick: Option<(usize, Ability)>,
    pub rules: RuleOptions,
    pub focus: usize,
    pub recruit: bool,
    /// Current page of the stepped flow (see [`Creation::steps`]).
    pub step: usize,
    /// On-screen keyboard open for this hero.
    pub keys_open: Option<usize>,
    /// Next typed letter on the on-screen keyboard is uppercase.
    pub shift: bool,
    seed: u64,
    taken: Vec<String>,
}

pub enum CreateOutcome {
    Back,
    NewGame(Box<Game>),
    Recruit(Box<Hero>),
}

fn time_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x5EED)
}

fn name_char_ok(ch: char) -> bool {
    ch.is_alphanumeric() || ch == ' ' || ch == '\'' || ch == '-'
}

impl Creation {
    pub fn new(recruit: bool) -> Self {
        let seed = time_seed();
        let mut c = Creation {
            rng: Rng::new(seed),
            heroes: vec![],
            archetypes: vec![],
            swap_pick: None,
            rules: RuleOptions::default(),
            focus: 0,
            recruit,
            step: 0,
            keys_open: None,
            shift: true,
            seed,
            taken: vec![],
        };
        c.set_size(1);
        c
    }

    /// Rename the (recruit) heroes so they don't share a name with the given ones.
    pub fn avoid_names(&mut self, names: &[String]) {
        self.taken = names.to_vec();
        for i in 0..self.heroes.len() {
            if self.taken.contains(&self.heroes[i].name) {
                let n = self.random_name();
                self.heroes[i].name = n;
            }
        }
    }

    fn random_name(&mut self) -> String {
        let mut taken: Vec<String> = self.heroes.iter().map(|h| h.name.clone()).collect();
        taken.extend(self.taken.iter().cloned());
        for _ in 0..20 {
            let n = STARTING_NAMES[self.rng.index(STARTING_NAMES.len())].to_string();
            if !taken.contains(&n) {
                return n;
            }
        }
        "Nameless".into()
    }

    fn roll(&mut self, i: usize) {
        let arch = self
            .archetypes
            .get(i)
            .copied()
            .unwrap_or(Archetype::ALL[i % 6]);
        let name = self
            .heroes
            .get(i)
            .map(|h| h.name.clone())
            .unwrap_or_else(|| self.random_name());
        let hero = Hero::roll(&mut self.rng, i as u32 + 1, name, arch);
        if i < self.heroes.len() {
            self.heroes[i] = hero;
        } else {
            self.heroes.push(hero);
        }
    }

    fn set_size(&mut self, n: usize) {
        let n = n.clamp(1, 3);
        while self.heroes.len() < n {
            self.archetypes
                .push(Archetype::ALL[(self.heroes.len() * 2) % 6]);
            let i = self.heroes.len();
            self.roll(i);
        }
        self.heroes.truncate(n);
        self.archetypes.truncate(n);
        self.focus = self.focus.min(n - 1);
        self.step = self.step.min(self.last_step());
    }

    // ---- Steps ---------------------------------------------------------------------------------

    /// Index of the Review page. Normal: 0 crew, 1..=n heroes, n+1 review. Recruit: 0 hero, 1 review.
    pub fn last_step(&self) -> usize {
        if self.recruit {
            1
        } else {
            self.heroes.len() + 1
        }
    }

    /// Number of pages in the stepped flow.
    pub fn steps(&self) -> usize {
        self.last_step() + 1
    }

    /// The hero edited on a page, if it is a hero page.
    pub fn hero_at(&self, step: usize) -> Option<usize> {
        if self.recruit {
            (step == 0).then_some(0)
        } else if step >= 1 && step <= self.heroes.len() {
            Some(step - 1)
        } else {
            None
        }
    }

    pub fn is_review(&self) -> bool {
        self.step == self.last_step()
    }

    fn go_step(&mut self, s: usize) {
        self.step = s.min(self.last_step());
        self.swap_pick = None;
        self.keys_open = None;
        if let Some(h) = self.hero_at(self.step) {
            self.focus = h;
        }
    }

    // ---- Name editing --------------------------------------------------------------------------

    /// Append one character to hero `i`'s name if allowed. Returns true when it was added.
    fn push_char(&mut self, i: usize, ch: char) -> bool {
        let Some(h) = self.heroes.get_mut(i) else {
            return false;
        };
        if name_char_ok(ch) && h.name.chars().count() < NAME_MAX {
            h.name.push(ch);
            true
        } else {
            false
        }
    }

    fn reset_shift(&mut self, i: usize) {
        self.shift = self
            .heroes
            .get(i)
            .is_none_or(|h| h.name.is_empty() || h.name.ends_with(' '));
    }

    /// Text committed by an IME or paste: returns true if the name changed.
    pub fn commit_text(&mut self, s: &str) -> bool {
        let i = self.keys_open.unwrap_or(self.focus);
        let mut changed = false;
        for ch in s.chars() {
            changed |= self.push_char(i, ch);
        }
        changed
    }

    pub fn apply(&mut self, act: CreateAct) -> Option<CreateOutcome> {
        match act {
            CreateAct::PartySize(n) if !self.recruit => self.set_size(n),
            CreateAct::PartySize(_) => {}
            CreateAct::Reroll(i) => self.roll(i),
            CreateAct::Look(i) => {
                let s = self.rng.next_u32();
                if let Some(h) = self.heroes.get_mut(i) {
                    h.appearance.seed = s;
                }
            }
            CreateAct::Name(i) => {
                let n = self.random_name();
                if let Some(h) = self.heroes.get_mut(i) {
                    h.name = n;
                }
                self.reset_shift(i);
            }
            CreateAct::SetArchetype(i, a) => {
                if self.archetypes.get(i).is_some_and(|r| *r != a) {
                    let look = self.heroes.get(i).map(|h| h.appearance.seed);
                    self.archetypes[i] = a;
                    self.roll(i);
                    if let (Some(s), Some(h)) = (look, self.heroes.get_mut(i)) {
                        h.appearance.seed = s;
                    }
                    self.swap_pick = None;
                }
            }
            CreateAct::SetDifficulty(d) => self.rules.difficulty = d,
            CreateAct::Swap(i, a) => match self.swap_pick {
                Some((j, b)) if j == i => {
                    if let Some(h) = self.heroes.get_mut(i) {
                        h.swap_abilities(a, b);
                    }
                    self.swap_pick = None;
                }
                _ => self.swap_pick = Some((i, a)),
            },
            CreateAct::Focus(i) => self.focus = i.min(self.heroes.len().saturating_sub(1)),
            CreateAct::Difficulty => {
                self.rules.difficulty = match self.rules.difficulty {
                    Difficulty::Rookie => Difficulty::Veteran,
                    Difficulty::Veteran => Difficulty::Gridbound,
                    Difficulty::Gridbound => Difficulty::Rookie,
                }
            }
            CreateAct::FixedArmor => self.rules.fixed_armor = !self.rules.fixed_armor,
            CreateAct::Exploding => self.rules.exploding_dice = !self.rules.exploding_dice,
            CreateAct::Crits => self.rules.critical_hits = !self.rules.critical_hits,
            CreateAct::Step(s) => self.go_step(s),
            CreateAct::OpenKeys(i) => {
                if i < self.heroes.len() {
                    self.focus = i;
                    self.keys_open = Some(i);
                    self.reset_shift(i);
                }
            }
            CreateAct::CloseKeys => self.keys_open = None,
            CreateAct::Key(ch) => {
                let i = self.keys_open.unwrap_or(self.focus);
                if ch == SHIFT_KEY {
                    self.shift = !self.shift;
                } else if self.push_char(i, ch) {
                    self.shift = ch == ' ';
                }
            }
            CreateAct::Backspace => {
                let i = self.keys_open.unwrap_or(self.focus);
                if let Some(h) = self.heroes.get_mut(i) {
                    h.name.pop();
                }
                self.reset_shift(i);
            }
            CreateAct::ClearName => {
                let i = self.keys_open.unwrap_or(self.focus);
                if let Some(h) = self.heroes.get_mut(i) {
                    h.name.clear();
                }
                self.shift = true;
            }
            CreateAct::Back => {
                if self.keys_open.is_some() {
                    self.keys_open = None;
                } else if self.step > 0 {
                    self.go_step(self.step - 1);
                } else {
                    return Some(CreateOutcome::Back);
                }
            }
            CreateAct::Start => {
                // Nobody enters the grid nameless.
                for i in 0..self.heroes.len() {
                    let trimmed = self.heroes[i].name.trim().to_string();
                    self.heroes[i].name = if trimmed.is_empty() {
                        self.random_name()
                    } else {
                        trimmed
                    };
                }
                if self.recruit {
                    return self
                        .heroes
                        .first()
                        .cloned()
                        .map(|h| CreateOutcome::Recruit(Box::new(h)));
                }
                let mut heroes = self.heroes.clone();
                for (i, h) in heroes.iter_mut().enumerate() {
                    h.id = i as u32 + 1;
                }
                return Some(CreateOutcome::NewGame(Box::new(Game::new(
                    self.seed, heroes, self.rules,
                ))));
            }
        }
        None
    }

    /// Desktop typing into the focused hero's name. Returns true if the key was consumed.
    pub fn typing(&mut self, key: &Key) -> bool {
        let i = self.keys_open.unwrap_or(self.focus);
        if i >= self.heroes.len() {
            return false;
        }
        match key {
            Key::Backspace => {
                self.heroes[i].name.pop();
                true
            }
            Key::Character(c) => self.commit_text(c.as_str()),
            Key::Space => {
                self.push_char(i, ' ');
                true
            }
            Key::Enter if self.keys_open.is_some() => {
                self.keys_open = None;
                true
            }
            _ => false,
        }
    }
}

// ---- Shared widgets (also used by menu.rs) ---------------------------------------------------------

fn label_color(kind: BtnKind, selected: bool) -> Color {
    Btn {
        kind,
        enabled: true,
        selected,
    }
    .colors(false, false)
    .2
}

/// A tappable container: build any children with `.with_children`.
pub fn tap<'a>(
    p: &'a mut ChildSpawnerCommands,
    act: UiAct,
    kind: BtnKind,
    selected: bool,
    node: Node,
) -> EntityCommands<'a> {
    let btn = Btn {
        kind,
        enabled: true,
        selected,
    };
    let (bg, border, _) = btn.colors(false, false);
    p.spawn((
        Button,
        Hovered::default(),
        btn,
        act,
        Node {
            border: UiRect::all(px(1)),
            flex_shrink: 0.0,
            ..node
        },
        BackgroundColor(bg),
        BorderColor::all(border),
    ))
}

/// Centred, touch-sized button. `grow > 0` shares a row proportionally; 0 fills a column.
#[allow(clippy::too_many_arguments)]
pub fn big_button(
    p: &mut ChildSpawnerCommands,
    f: &Fonts,
    label: impl AsRef<str>,
    hint: Option<&str>,
    act: UiAct,
    kind: BtnKind,
    enabled: bool,
    selected: bool,
    grow: f32,
) -> Entity {
    let btn = Btn {
        kind,
        enabled,
        selected,
    };
    let (_, _, fg) = btn.colors(false, false);
    let mut e = tap(
        p,
        act,
        kind,
        selected,
        Node {
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            flex_grow: grow,
            flex_basis: if grow > 0.0 { px(0) } else { Val::Auto },
            min_height: px(touch().max(44.0)),
            padding: UiRect::axes(px(8), px(4)),
            ..default()
        },
    );
    if !enabled {
        e.insert((
            InteractionDisabled,
            Btn {
                kind,
                enabled,
                selected,
            },
            BackgroundColor(PANEL),
            BorderColor::all(DIM),
        ));
    }
    let label = label.as_ref().to_string();
    let hint = hint.filter(|h| !h.is_empty()).map(str::to_string);
    e.with_children(|b| {
        b.spawn((text(f, &label, BODY, fg), BtnLabel));
        if let Some(h) = hint {
            b.spawn(text(f, h, SMALL, if enabled { SHADE } else { DIM }));
        }
    });
    e.id()
}

/// Small centred key for the keyboard and compact pickers.
#[allow(clippy::too_many_arguments)]
fn key(
    p: &mut ChildSpawnerCommands,
    f: &Fonts,
    label: &str,
    act: UiAct,
    kind: BtnKind,
    selected: bool,
    grow: f32,
    size: f32,
) {
    let fg = label_color(kind, selected);
    tap(
        p,
        act,
        kind,
        selected,
        Node {
            flex_grow: grow,
            flex_basis: px(0),
            min_width: px(0),
            min_height: px(touch().max(44.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: UiRect::axes(px(2), px(2)),
            ..default()
        },
    )
    .with_child((text(f, label, size, fg), BtnLabel));
}

fn portrait(
    p: &mut ChildSpawnerCommands,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
    seed: u32,
    arch: Archetype,
    size: f32,
) {
    let img = cache.get(images, Sprite::Hero(seed, arch as u8));
    p.spawn((
        ImageNode::new(img),
        Node {
            width: px(size),
            height: px(size),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(PANEL_HI),
    ));
}

fn gear_groups(hero: &Hero) -> Vec<(&'static str, Vec<String>)> {
    vec![
        ("Weapons", hero.weapons.iter().map(|it| it.name()).collect()),
        ("Armor", hero.armor.iter().map(|it| it.name()).collect()),
        ("Chips", hero.chips.iter().map(|it| it.name()).collect()),
        (
            "Implants",
            hero.implants.iter().map(|it| it.name()).collect(),
        ),
    ]
}

fn abilities_line(hero: &Hero) -> String {
    Ability::ALL
        .iter()
        .map(|a| format!("{} {:+}", a.short(), hero.abilities.get(*a)))
        .collect::<Vec<_>>()
        .join("  ")
}

fn rules_summary(c: &Creation) -> String {
    let on = |b: bool| if b { "on" } else { "off" };
    format!(
        "Difficulty: {}\nFixed armor: {}   Exploding dice: {}   Critical hits: {}",
        c.rules.difficulty.name(),
        on(c.rules.fixed_armor),
        on(c.rules.exploding_dice),
        on(c.rules.critical_hits)
    )
}

fn name_field(
    p: &mut ChildSpawnerCommands,
    f: &Fonts,
    c: &Creation,
    i: usize,
    hero: &Hero,
    layout: &Layout,
) {
    let editing = c.keys_open == Some(i) || (c.focus == i && !layout.touch);
    let act = if layout.touch {
        CreateAct::OpenKeys(i)
    } else {
        CreateAct::Focus(i)
    };
    p.spawn(text(f, "Name (tap to type)", SMALL, SHADE));
    tap(
        p,
        UiAct::Create(act),
        BtnKind::Quiet,
        editing,
        Node {
            min_height: px(touch().max(40.0)),
            padding: UiRect::axes(px(10), px(4)),
            justify_content: JustifyContent::Center,
            ..default()
        },
    )
    .with_child(text(
        f,
        format!("{}{}", hero.name, if editing { "_" } else { "" }),
        BODY + 4.0,
        INK,
    ));
}

// ---- Screen ----------------------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn rebuild_create(
    mut commands: Commands,
    mut ui: ResMut<Ui>,
    roots: Query<Entity, With<UiRoot>>,
    fonts: Res<Fonts>,
    creation: Res<Creation>,
    layout: Res<Layout>,
    mut cache: ResMut<SpriteCache>,
    mut images: ResMut<Assets<Image>>,
) {
    if !ui.dirty {
        return;
    }
    ui.dirty = false;
    clear_root(&mut commands, &roots);
    let f = &*fonts;
    let c = &*creation;
    let l = &*layout;
    let stepped = l.phone() || l.compact;
    commands.spawn(root_node()).with_children(|root| {
        if stepped {
            stepped_ui(root, f, c, l, &mut cache, &mut images);
        } else {
            wide_ui(root, f, c, l, &mut cache, &mut images);
        }
        if let Some(i) = c.keys_open {
            keyboard_sheet(root, f, c, i, l);
        }
    });
}

// ---- Stepped (touch) flow --------------------------------------------------------------------------

fn step_title(c: &Creation) -> String {
    if c.recruit && c.step == 0 {
        "A new delver".into()
    } else if c.is_review() {
        "Review".into()
    } else if let Some(h) = c.hero_at(c.step) {
        format!("Hero {} of {}", h + 1, c.heroes.len())
    } else {
        "Crew".into()
    }
}

fn stepped_ui(
    root: &mut ChildSpawnerCommands,
    f: &Fonts,
    c: &Creation,
    l: &Layout,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
) {
    let ins = l.insets;
    root.spawn(Node {
        width: percent(100),
        height: percent(100),
        min_width: px(0),
        min_height: px(0),
        flex_direction: FlexDirection::Column,
        padding: UiRect {
            left: px(ins.left),
            right: px(ins.right),
            top: px(ins.top),
            bottom: px(0),
        },
        ..default()
    })
    .with_children(|page| {
        // Header with the step indicator.
        page.spawn(Node {
            padding: UiRect::axes(px(12), px(6)),
            justify_content: JustifyContent::SpaceBetween,
            ..row()
        })
        .with_children(|h| {
            h.spawn(head(f, step_title(c), TITLE * 0.8, INK));
            h.spawn(Node {
                align_items: AlignItems::End,
                ..col()
            })
            .with_children(|s| {
                s.spawn(text(
                    f,
                    format!("Step {} of {}", c.step + 1, c.steps()),
                    SMALL,
                    SHADE,
                ));
                s.spawn(Node {
                    column_gap: px(4),
                    ..row()
                })
                .with_children(|dots| {
                    for n in 0..c.steps() {
                        dots.spawn((
                            Node {
                                width: px(if n == c.step { 18 } else { 10 }),
                                height: px(6),
                                ..default()
                            },
                            BackgroundColor(if n == c.step { CYAN } else { DIM }),
                        ));
                    }
                });
            });
        });

        // Scrollable content.
        page.spawn((
            ScrollArea,
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                overflow: Overflow::scroll_y(),
                padding: UiRect::axes(px(12), px(6)),
                ..default()
            },
        ))
        .with_children(|scroll| {
            scroll
                .spawn(Node {
                    width: percent(100),
                    max_width: px(560),
                    row_gap: px(10),
                    ..col()
                })
                .with_children(|body| {
                    if c.is_review() {
                        review_page(body, f, c, cache, images);
                    } else if let Some(i) = c.hero_at(c.step) {
                        hero_page(body, f, c, i, l, cache, images);
                    } else {
                        crew_page(body, f, c);
                    }
                });
        });

        // Pinned action bar.
        page.spawn(Node {
            width: percent(100),
            padding: UiRect {
                left: px(12),
                right: px(12),
                top: px(6),
                bottom: px(8.0 + ins.bottom),
            },
            column_gap: px(8),
            align_items: AlignItems::Stretch,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|bar| {
            big_button(
                bar,
                f,
                "Back",
                None,
                UiAct::Create(CreateAct::Back),
                BtnKind::Quiet,
                true,
                false,
                1.0,
            );
            if c.is_review() {
                big_button(
                    bar,
                    f,
                    if c.recruit {
                        "Descend"
                    } else {
                        "Begin the descent"
                    },
                    None,
                    UiAct::Create(CreateAct::Start),
                    BtnKind::Primary,
                    true,
                    false,
                    2.0,
                );
            } else {
                big_button(
                    bar,
                    f,
                    "Next",
                    None,
                    UiAct::Create(CreateAct::Step(c.step + 1)),
                    BtnKind::Primary,
                    true,
                    false,
                    2.0,
                );
            }
        });
    });
}

fn section(p: &mut ChildSpawnerCommands, f: &Fonts, title: &str) {
    p.spawn(head(f, title, HEAD, CYAN));
}

fn crew_page(p: &mut ChildSpawnerCommands, f: &Fonts, c: &Creation) {
    section(p, f, "Party size");
    p.spawn(Node {
        column_gap: px(6),
        ..row()
    })
    .with_children(|r| {
        for n in 1..=3 {
            let label = match n {
                1 => "1 Solo",
                2 => "2 Duo",
                _ => "3 Trio",
            };
            let sel = c.heroes.len() == n;
            big_button(
                r,
                f,
                label,
                None,
                UiAct::Create(CreateAct::PartySize(n)),
                BtnKind::Normal,
                true,
                sel,
                1.0,
            );
        }
    });
    p.spawn(text(
        f,
        "More delvers survive longer but split the scrip and the spotlight.",
        SMALL,
        SHADE,
    ));

    section(p, f, "Difficulty");
    for (d, hint) in [
        (
            Difficulty::Rookie,
            "Enemies have 1 less HP. A gentler descent.",
        ),
        (Difficulty::Veteran, "The standard experience."),
        (
            Difficulty::Gridbound,
            "Enemies have 2 more HP. Brutal and unforgiving.",
        ),
    ] {
        big_button(
            p,
            f,
            d.name(),
            Some(hint),
            UiAct::Create(CreateAct::SetDifficulty(d)),
            BtnKind::Normal,
            true,
            c.rules.difficulty == d,
            0.0,
        );
    }

    section(p, f, "Optional rules");
    let r = &c.rules;
    for (label, hint, on, act) in [
        (
            "Fixed armor",
            "Armor takes off half its die instead of rolling it. Faster fights.",
            r.fixed_armor,
            CreateAct::FixedArmor,
        ),
        (
            "Exploding dice",
            "Damage dice that roll their maximum roll again.",
            r.exploding_dice,
            CreateAct::Exploding,
        ),
        (
            "Critical hits",
            "A natural 20 on an attack doubles its damage.",
            r.critical_hits,
            CreateAct::Crits,
        ),
    ] {
        big_button(
            p,
            f,
            format!("[{}] {label}", if on { "x" } else { " " }),
            Some(hint),
            UiAct::Create(act),
            BtnKind::Quiet,
            true,
            on,
            0.0,
        );
    }
}

fn hero_page(
    p: &mut ChildSpawnerCommands,
    f: &Fonts,
    c: &Creation,
    i: usize,
    l: &Layout,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
) {
    let hero = &c.heroes[i];
    p.spawn(Node {
        column_gap: px(12),
        ..row()
    })
    .with_children(|r| {
        portrait(
            r,
            cache,
            images,
            hero.appearance.seed,
            hero.archetype,
            112.0,
        );
        r.spawn(Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(0),
            ..col()
        })
        .with_children(|n| {
            name_field(n, f, c, i, hero, l);
            n.spawn(row()).with_children(|b| {
                big_button(
                    b,
                    f,
                    "Random",
                    None,
                    UiAct::Create(CreateAct::Name(i)),
                    BtnKind::Normal,
                    true,
                    false,
                    1.0,
                );
                big_button(
                    b,
                    f,
                    "New look",
                    None,
                    UiAct::Create(CreateAct::Look(i)),
                    BtnKind::Normal,
                    true,
                    false,
                    1.0,
                );
            });
        });
    });
    p.spawn(text(
        f,
        format!("HP {}    Luck {}", hero.max_hp, hero.luck),
        BODY + 2.0,
        INK,
    ));

    section(p, f, "Archetype");
    p.spawn(Node {
        display: Display::Grid,
        grid_template_columns: RepeatedGridTrack::flex(2, 1.0),
        column_gap: px(6),
        row_gap: px(6),
        width: percent(100),
        ..default()
    })
    .with_children(|grid| {
        for a in Archetype::ALL {
            let sel = hero.archetype == a;
            let fg = label_color(BtnKind::Quiet, sel);
            tap(
                grid,
                UiAct::Create(CreateAct::SetArchetype(i, a)),
                BtnKind::Quiet,
                sel,
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(6),
                    padding: UiRect::all(px(4)),
                    min_height: px(touch().max(48.0)),
                    ..row()
                },
            )
            .with_children(|card| {
                portrait(card, cache, images, hero.appearance.seed, a, 40.0);
                card.spawn((text(f, a.name(), BODY, fg), BtnLabel));
            });
        }
    });
    p.spawn(text(f, hero.archetype.blurb(), BODY, INK));

    section(p, f, "Abilities - tap two to swap");
    let wide_grid = l.w >= 560.0;
    p.spawn(Node {
        display: Display::Grid,
        grid_template_columns: RepeatedGridTrack::flex(if wide_grid { 2 } else { 1 }, 1.0),
        column_gap: px(6),
        row_gap: px(6),
        width: percent(100),
        ..default()
    })
    .with_children(|grid| {
        for a in Ability::ALL {
            let v = hero.abilities.get(a);
            let picked = c.swap_pick == Some((i, a));
            button_sel(
                grid,
                f,
                format!("{} {:+}", a.name(), v),
                Some(a.usage()),
                UiAct::Create(CreateAct::Swap(i, a)),
                BtnKind::Quiet,
                true,
                picked,
            );
        }
    });
    if matches!(c.swap_pick, Some((j, _)) if j == i) {
        p.spawn(text(f, "Now tap the ability to trade with.", SMALL, GLOW));
    }
    big_button(
        p,
        f,
        "Reroll stats",
        Some("Rolls new abilities and a new look; keeps name and archetype."),
        UiAct::Create(CreateAct::Reroll(i)),
        BtnKind::Normal,
        true,
        false,
        0.0,
    );

    section(p, f, "Starting gear");
    for (label, items) in gear_groups(hero) {
        if !items.is_empty() {
            p.spawn(text(
                f,
                format!("{label}: {}", items.join(", ")),
                BODY - 1.0,
                INK,
            ));
        }
    }
}

fn review_page(
    p: &mut ChildSpawnerCommands,
    f: &Fonts,
    c: &Creation,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
) {
    p.spawn(text(f, "Tap a hero to edit them.", SMALL, SHADE));
    for (i, hero) in c.heroes.iter().enumerate() {
        let target = if c.recruit { 0 } else { i + 1 };
        tap(
            p,
            UiAct::Create(CreateAct::Step(target)),
            BtnKind::Quiet,
            false,
            Node {
                column_gap: px(10),
                padding: UiRect::all(px(8)),
                align_items: AlignItems::Start,
                ..row()
            },
        )
        .with_children(|card| {
            portrait(
                card,
                cache,
                images,
                hero.appearance.seed,
                hero.archetype,
                64.0,
            );
            card.spawn(Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                ..col()
            })
            .with_children(|t| {
                t.spawn(head(f, &hero.name, HEAD + 2.0, INK));
                t.spawn(text(
                    f,
                    format!(
                        "{}   HP {}  Luck {}",
                        hero.archetype.name(),
                        hero.max_hp,
                        hero.luck
                    ),
                    BODY,
                    CYAN,
                ));
                t.spawn(text(f, abilities_line(hero), BODY - 1.0, INK));
                let gear: Vec<String> =
                    gear_groups(hero).into_iter().flat_map(|(_, v)| v).collect();
                t.spawn(text(f, gear.join(", "), SMALL, SHADE));
            });
        });
    }
    if !c.recruit {
        section(p, f, "Rules");
        p.spawn(text(f, rules_summary(c), BODY - 1.0, INK));
    }
}

// ---- On-screen keyboard ------------------------------------------------------------------------------

fn keyboard_sheet(root: &mut ChildSpawnerCommands, f: &Fonts, c: &Creation, i: usize, l: &Layout) {
    let ins = l.insets;
    let name = c.heroes.get(i).map(|h| h.name.as_str()).unwrap_or("");
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            right: px(0),
            top: px(0),
            bottom: px(0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::FlexEnd,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
        ZIndex(50),
    ))
    .with_children(|back| {
        back.spawn((
            Node {
                width: percent(100),
                max_width: px(640),
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                padding: UiRect {
                    left: px(6.0 + ins.left),
                    right: px(6.0 + ins.right),
                    top: px(6),
                    bottom: px(6.0 + ins.bottom),
                },
                border: UiRect::top(px(2)),
                ..default()
            },
            BackgroundColor(PANEL_HI),
            BorderColor::all(CYAN),
        ))
        .with_children(|sheet| {
            sheet
                .spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    padding: UiRect::axes(px(6), px(2)),
                    ..row()
                })
                .with_children(|r| {
                    r.spawn(head(f, format!("{name}_"), HEAD + 3.0, INK));
                    r.spawn(text(
                        f,
                        format!("{}/{}", name.chars().count(), NAME_MAX),
                        SMALL,
                        SHADE,
                    ));
                });
            let shift = c.shift;
            let letter = |ch: char| {
                if shift {
                    ch.to_ascii_uppercase()
                } else {
                    ch.to_ascii_lowercase()
                }
            };
            let rows = ["qwertyuiop", "asdfghjkl", "zxcvbnm"];
            for (n, keys) in rows.iter().enumerate() {
                sheet
                    .spawn(Node {
                        width: percent(100),
                        column_gap: px(3),
                        ..row()
                    })
                    .with_children(|r| {
                        if n == 2 {
                            key(
                                r,
                                f,
                                "Shift",
                                UiAct::Create(CreateAct::Key(SHIFT_KEY)),
                                BtnKind::Normal,
                                shift,
                                1.5,
                                BODY - 2.0,
                            );
                        }
                        for ch in keys.chars() {
                            let ch = letter(ch);
                            key(
                                r,
                                f,
                                &ch.to_string(),
                                UiAct::Create(CreateAct::Key(ch)),
                                BtnKind::Normal,
                                false,
                                1.0,
                                BODY + 2.0,
                            );
                        }
                        if n == 2 {
                            key(
                                r,
                                f,
                                "Del",
                                UiAct::Create(CreateAct::Backspace),
                                BtnKind::Danger,
                                false,
                                1.5,
                                BODY - 2.0,
                            );
                        }
                    });
            }
            sheet
                .spawn(Node {
                    width: percent(100),
                    column_gap: px(3),
                    ..row()
                })
                .with_children(|r| {
                    key(
                        r,
                        f,
                        "Space",
                        UiAct::Create(CreateAct::Key(' ')),
                        BtnKind::Normal,
                        false,
                        3.0,
                        BODY - 2.0,
                    );
                    key(
                        r,
                        f,
                        "'",
                        UiAct::Create(CreateAct::Key('\'')),
                        BtnKind::Normal,
                        false,
                        1.0,
                        BODY + 2.0,
                    );
                    key(
                        r,
                        f,
                        "-",
                        UiAct::Create(CreateAct::Key('-')),
                        BtnKind::Normal,
                        false,
                        1.0,
                        BODY + 2.0,
                    );
                    key(
                        r,
                        f,
                        "Clear",
                        UiAct::Create(CreateAct::ClearName),
                        BtnKind::Quiet,
                        false,
                        1.6,
                        BODY - 3.0,
                    );
                    key(
                        r,
                        f,
                        "Random",
                        UiAct::Create(CreateAct::Name(i)),
                        BtnKind::Quiet,
                        false,
                        2.2,
                        BODY - 3.0,
                    );
                    key(
                        r,
                        f,
                        "Done",
                        UiAct::Create(CreateAct::CloseKeys),
                        BtnKind::Primary,
                        false,
                        1.8,
                        BODY - 2.0,
                    );
                });
        });
    });
}

// ---- Wide (desktop) page -------------------------------------------------------------------------------

fn wide_ui(
    root: &mut ChildSpawnerCommands,
    f: &Fonts,
    c: &Creation,
    l: &Layout,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
) {
    let ins = l.insets;
    root.spawn(Node {
        width: percent(100),
        height: percent(100),
        min_width: px(0),
        min_height: px(0),
        flex_direction: FlexDirection::Column,
        padding: UiRect {
            left: px(ins.left),
            right: px(ins.right),
            top: px(ins.top),
            bottom: px(ins.bottom),
        },
        ..default()
    })
    .with_children(|root| {
        // Header
        root.spawn(Node {
            padding: UiRect::axes(px(14), px(8)),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..row()
        })
        .with_children(|h| {
            h.spawn(col()).with_children(|t| {
                t.spawn(head(
                    f,
                    if c.recruit {
                        "A new delver"
                    } else {
                        "Assemble your crew"
                    },
                    TITLE * 0.8,
                    INK,
                ));
                t.spawn(text(
                    f,
                    "BRN melee & doors | REF dodge & flee | FOC ranged, chips, bargains | GRT toxins & harm",
                    SMALL - 1.0,
                    SHADE,
                ));
            });
            h.spawn(row()).with_children(|r| {
                if !c.recruit {
                    r.spawn(text(f, "Party:", BODY, SHADE));
                    for n in 1..=3 {
                        button_sel(
                            r,
                            f,
                            n.to_string(),
                            None,
                            UiAct::Create(CreateAct::PartySize(n)),
                            BtnKind::Quiet,
                            true,
                            c.heroes.len() == n,
                        );
                    }
                }
            });
        });
        // Hero cards
        // The cards scroll vertically when a short or touch-sized window cannot show them whole.
        root.spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_height: px(0),
                flex_direction: FlexDirection::Column,
                overflow: Overflow::scroll_y(),
                ..default()
            },
            bevy::ui_widgets::ScrollArea,
        ))
        .with_children(|scroller| {
            scroller
                .spawn(Node {
                    flex_shrink: 0.0,
                    padding: UiRect::axes(px(10), px(0)),
                    column_gap: px(8),
                    align_items: AlignItems::Stretch,
                    ..row()
                })
                .with_children(|cards| {
                    for (i, hero) in c.heroes.iter().enumerate() {
                        hero_card(cards, f, c, l, i, hero, cache, images);
                    }
                });
        });
        // Rules + start
        root.spawn(Node {
            flex_shrink: 0.0,
            padding: UiRect::all(px(10)),
            justify_content: JustifyContent::SpaceBetween,
            flex_wrap: FlexWrap::Wrap,
            row_gap: px(6),
            ..row()
        })
        .with_children(|b| {
            b.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                ..row()
            })
            .with_children(|r| {
                if !c.recruit {
                    let rules = &c.rules;
                    button(
                        r,
                        f,
                        format!("Difficulty: {}", rules.difficulty.name()),
                        None,
                        UiAct::Create(CreateAct::Difficulty),
                        BtnKind::Quiet,
                        true,
                    );
                    button_sel(
                        r,
                        f,
                        "Fixed armor",
                        None,
                        UiAct::Create(CreateAct::FixedArmor),
                        BtnKind::Quiet,
                        true,
                        rules.fixed_armor,
                    );
                    button_sel(
                        r,
                        f,
                        "Exploding dice",
                        None,
                        UiAct::Create(CreateAct::Exploding),
                        BtnKind::Quiet,
                        true,
                        rules.exploding_dice,
                    );
                    button_sel(
                        r,
                        f,
                        "Critical hits",
                        None,
                        UiAct::Create(CreateAct::Crits),
                        BtnKind::Quiet,
                        true,
                        rules.critical_hits,
                    );
                }
            });
            b.spawn(row()).with_children(|r| {
                button(
                    r,
                    f,
                    "Back",
                    None,
                    UiAct::Create(CreateAct::Back),
                    BtnKind::Quiet,
                    true,
                );
                button(
                    r,
                    f,
                    if c.recruit {
                        "Descend"
                    } else {
                        "Begin the descent"
                    },
                    None,
                    UiAct::Create(CreateAct::Start),
                    BtnKind::Primary,
                    true,
                );
            });
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn hero_card(
    p: &mut ChildSpawnerCommands,
    f: &Fonts,
    c: &Creation,
    l: &Layout,
    i: usize,
    hero: &Hero,
    cache: &mut SpriteCache,
    images: &mut Assets<Image>,
) {
    let focused = c.focus == i;
    p.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            flex_grow: 1.0,
            flex_basis: px(0),
            min_width: px(0),
            padding: UiRect::all(px(8)),
            row_gap: px(3),
            border: UiRect::all(px(1)),
            ..default()
        },
        BackgroundColor(PANEL),
        BorderColor::all(if focused { GLOW } else { DIM }),
    ))
    .with_children(|card| {
        card.spawn(row()).with_children(|r| {
            portrait(r, cache, images, hero.appearance.seed, hero.archetype, 64.0);
            r.spawn(Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
                ..col()
            })
            .with_children(|c2| {
                name_field(c2, f, c, i, hero, l);
                c2.spawn(text(
                    f,
                    format!("HP {}   Luck {}", hero.max_hp, hero.luck),
                    BODY,
                    INK,
                ));
                c2.spawn(row()).with_children(|b| {
                    button(
                        b,
                        f,
                        "Random",
                        None,
                        UiAct::Create(CreateAct::Name(i)),
                        BtnKind::Quiet,
                        true,
                    );
                    button(
                        b,
                        f,
                        "Look",
                        None,
                        UiAct::Create(CreateAct::Look(i)),
                        BtnKind::Quiet,
                        true,
                    );
                });
            });
        });
        card.spawn(text(f, "Abilities - tap two to swap them", SMALL, SHADE));
        card.spawn(Node {
            display: Display::Grid,
            grid_template_columns: RepeatedGridTrack::flex(2, 1.0),
            column_gap: px(4),
            row_gap: px(4),
            ..default()
        })
        .with_children(|grid| {
            for a in Ability::ALL {
                let v = hero.abilities.get(a);
                let picked = c.swap_pick == Some((i, a));
                button_sel(
                    grid,
                    f,
                    format!("{} {:+}", a.short(), v),
                    None,
                    UiAct::Create(CreateAct::Swap(i, a)),
                    BtnKind::Quiet,
                    true,
                    picked,
                );
            }
        });
        let gear: Vec<String> = gear_groups(hero).into_iter().flat_map(|(_, v)| v).collect();
        card.spawn(text(f, hero.archetype.blurb(), SMALL - 1.0, SHADE));
        card.spawn(text(f, format!("Gear: {}", gear.join(", ")), SMALL, INK));
        card.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });
        card.spawn(text(f, "Archetype", SMALL, SHADE));
        card.spawn(Node {
            display: Display::Grid,
            grid_template_columns: RepeatedGridTrack::flex(3, 1.0),
            column_gap: px(3),
            row_gap: px(3),
            ..default()
        })
        .with_children(|grid| {
            for a in Archetype::ALL {
                let sel = hero.archetype == a;
                let fg = label_color(BtnKind::Quiet, sel);
                tap(
                    grid,
                    UiAct::Create(CreateAct::SetArchetype(i, a)),
                    BtnKind::Quiet,
                    sel,
                    Node {
                        min_height: px(touch()),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(px(2), px(2)),
                        ..default()
                    },
                )
                .with_child((text(f, a.name(), SMALL - 1.0, fg), BtnLabel));
            }
        });
        button(
            card,
            f,
            "Reroll stats",
            None,
            UiAct::Create(CreateAct::Reroll(i)),
            BtnKind::Normal,
            true,
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(c: &Creation, i: usize) -> String {
        c.heroes[i].name.clone()
    }

    #[test]
    fn steps_and_clamping() {
        let mut c = Creation::new(false);
        assert_eq!(c.steps(), 3); // crew, hero 1, review
        c.apply(CreateAct::PartySize(3));
        assert_eq!(c.steps(), 5);
        assert_eq!(c.hero_at(0), None);
        assert_eq!(c.hero_at(3), Some(2));
        assert_eq!(c.hero_at(4), None);
        c.apply(CreateAct::Step(99));
        assert_eq!(c.step, 4);
        assert!(c.is_review());
        c.apply(CreateAct::PartySize(1));
        assert_eq!(c.step, 2, "shrinking the party keeps the step in range");
    }

    #[test]
    fn back_walks_steps_then_leaves() {
        let mut c = Creation::new(false);
        c.apply(CreateAct::Step(2));
        assert!(c.apply(CreateAct::Back).is_none());
        assert_eq!(c.step, 1);
        assert!(c.apply(CreateAct::Back).is_none());
        assert_eq!(c.step, 0);
        assert!(matches!(
            c.apply(CreateAct::Back),
            Some(CreateOutcome::Back)
        ));
    }

    #[test]
    fn back_closes_keyboard_first() {
        let mut c = Creation::new(false);
        c.apply(CreateAct::Step(1));
        c.apply(CreateAct::OpenKeys(0));
        assert_eq!(c.keys_open, Some(0));
        assert!(c.apply(CreateAct::Back).is_none());
        assert_eq!(c.keys_open, None);
        assert_eq!(c.step, 1);
    }

    #[test]
    fn recruit_has_hero_then_review() {
        let mut c = Creation::new(true);
        assert_eq!(c.steps(), 2);
        assert_eq!(c.hero_at(0), Some(0));
        assert_eq!(c.hero_at(1), None);
        c.apply(CreateAct::PartySize(3));
        assert_eq!(c.heroes.len(), 1);
        c.apply(CreateAct::Step(5));
        assert!(c.is_review());
        assert!(c.apply(CreateAct::Back).is_none());
        assert!(matches!(
            c.apply(CreateAct::Back),
            Some(CreateOutcome::Back)
        ));
        assert!(matches!(
            c.apply(CreateAct::Start),
            Some(CreateOutcome::Recruit(_))
        ));
    }

    #[test]
    fn name_editing_limits() {
        let mut c = Creation::new(false);
        c.apply(CreateAct::OpenKeys(0));
        c.apply(CreateAct::ClearName);
        for _ in 0..30 {
            c.apply(CreateAct::Key('A'));
        }
        assert_eq!(name(&c, 0).chars().count(), NAME_MAX);
        c.apply(CreateAct::Backspace);
        assert_eq!(name(&c, 0).chars().count(), NAME_MAX - 1);
        c.apply(CreateAct::ClearName);
        c.apply(CreateAct::Key('!'));
        assert_eq!(name(&c, 0), "");
        c.apply(CreateAct::Key('O'));
        c.apply(CreateAct::Key('\''));
        c.apply(CreateAct::Key('-'));
        c.apply(CreateAct::Key(' '));
        assert_eq!(name(&c, 0), "O'- ");
        assert!(c.shift, "capital after a space");
        assert!(!c.commit_text("@#"), "illegal text is rejected");
        assert!(c.commit_text("k9"));
        assert_eq!(name(&c, 0), "O'- k9");
    }

    #[test]
    fn empty_name_is_replaced_on_start() {
        let mut c = Creation::new(false);
        c.apply(CreateAct::ClearName);
        let Some(CreateOutcome::NewGame(g)) = c.apply(CreateAct::Start) else {
            panic!("expected a new game");
        };
        assert!(!g.heroes[0].name.trim().is_empty());
    }
}
