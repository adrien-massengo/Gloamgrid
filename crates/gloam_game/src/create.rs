//! Character creation (and recruiting a new adventurer after a wipe).

use crate::gfx::{Sprite, SpriteCache};
use crate::theme::*;
use crate::ui::*;
use bevy::input::keyboard::Key;
use bevy::prelude::*;
use gloam_core::Game;
use gloam_core::game::{Difficulty, RuleOptions};
use gloam_core::hero::{Archetype, Hero, STARTING_NAMES};
use gloam_core::rng::Rng;
use gloam_core::stats::Ability;

#[derive(Resource)]
pub struct Creation {
    rng: Rng,
    pub heroes: Vec<Hero>,
    pub archetypes: Vec<Archetype>,
    pub swap_pick: Option<(usize, Ability)>,
    pub rules: RuleOptions,
    pub focus: usize,
    pub recruit: bool,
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
            }
            CreateAct::Archetype(i) => {
                if let Some(r) = self.archetypes.get_mut(i) {
                    let idx = Archetype::ALL.iter().position(|x| x == r).unwrap_or(0);
                    *r = Archetype::ALL[(idx + 1) % 6];
                }
                self.roll(i);
            }
            CreateAct::Swap(i, a) => match self.swap_pick {
                Some((j, b)) if j == i => {
                    if let Some(h) = self.heroes.get_mut(i) {
                        h.swap_abilities(a, b);
                    }
                    self.swap_pick = None;
                }
                _ => self.swap_pick = Some((i, a)),
            },
            CreateAct::Focus(i) => self.focus = i,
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
            CreateAct::Back => return Some(CreateOutcome::Back),
            CreateAct::Start => {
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
        let Some(h) = self.heroes.get_mut(self.focus) else {
            return false;
        };
        match key {
            Key::Backspace => {
                h.name.pop();
                true
            }
            Key::Character(c) => {
                let mut changed = false;
                for ch in c.chars() {
                    if (ch.is_alphanumeric() || ch == ' ' || ch == '\'' || ch == '-')
                        && h.name.chars().count() < 16
                    {
                        h.name.push(ch);
                        changed = true;
                    }
                }
                changed
            }
            Key::Space => {
                if h.name.chars().count() < 16 {
                    h.name.push(' ');
                }
                true
            }
            _ => false,
        }
    }
}

pub fn rebuild_create(
    mut commands: Commands,
    mut ui: ResMut<Ui>,
    roots: Query<Entity, With<UiRoot>>,
    fonts: Res<Fonts>,
    creation: Res<Creation>,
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
    commands.spawn(root_node()).with_children(|root| {
        // Header
        root.spawn(Node { padding: UiRect::axes(px(14), px(8)), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..row() })
            .with_children(|h| {
                h.spawn(col()).with_children(|t| {
                    t.spawn(head(f, if c.recruit { "A new delver" } else { "Assemble your crew" }, TITLE * 0.8, INK));
                    t.spawn(text(f, "BRN melee & doors | REF dodge & flee | FOC ranged, chips, bargains | GRT toxins & harm", SMALL - 1.0, SHADE));
                });
                h.spawn(row()).with_children(|r| {
                    if !c.recruit {
                        r.spawn(text(f, "Party:", BODY, SHADE));
                        for n in 1..=3 {
                            button_sel(r, f, n.to_string(), None, UiAct::Create(CreateAct::PartySize(n)), BtnKind::Quiet, true, c.heroes.len() == n);
                        }
                    }
                });
            });
        // Hero cards
        root.spawn(Node { flex_grow: 1.0, padding: UiRect::axes(px(10), px(0)), column_gap: px(8), align_items: AlignItems::Stretch, ..row() })
            .with_children(|cards| {
                for (i, hero) in c.heroes.iter().enumerate() {
                    hero_card(cards, f, c, i, hero, &mut cache, &mut images);
                }
            });
        // Rules + start
        root.spawn(Node { padding: UiRect::all(px(10)), justify_content: JustifyContent::SpaceBetween, flex_wrap: FlexWrap::Wrap, row_gap: px(6), ..row() })
            .with_children(|b| {
                b.spawn(row()).with_children(|r| {
                    if !c.recruit {
                        let rules = &c.rules;
                        button(r, f, format!("Difficulty: {}", rules.difficulty.name()), None, UiAct::Create(CreateAct::Difficulty), BtnKind::Quiet, true);
                        button_sel(r, f, "Fixed armor", None, UiAct::Create(CreateAct::FixedArmor), BtnKind::Quiet, true, rules.fixed_armor);
                        button_sel(r, f, "Exploding dice", None, UiAct::Create(CreateAct::Exploding), BtnKind::Quiet, true, rules.exploding_dice);
                        button_sel(r, f, "Critical hits", None, UiAct::Create(CreateAct::Crits), BtnKind::Quiet, true, rules.critical_hits);
                    }
                });
                b.spawn(row()).with_children(|r| {
                    button(r, f, "Back", None, UiAct::Create(CreateAct::Back), BtnKind::Quiet, true);
                    button(r, f, if c.recruit { "Descend" } else { "Begin the descent" }, None, UiAct::Create(CreateAct::Start), BtnKind::Primary, true);
                });
            });
    });
}

fn hero_card(
    p: &mut ChildSpawnerCommands,
    f: &Fonts,
    c: &Creation,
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
            let img = cache.get(
                images,
                Sprite::Hero(hero.appearance.seed, hero.archetype as u8),
            );
            r.spawn((
                ImageNode::new(img),
                Node {
                    width: px(64),
                    height: px(64),
                    ..default()
                },
                BackgroundColor(PANEL_HI),
            ));
            r.spawn(col()).with_children(|c2| {
                let name = if focused && !cfg!(target_os = "android") {
                    format!("{}_", hero.name)
                } else {
                    hero.name.clone()
                };
                c2.spawn(head(f, name, HEAD + 2.0, INK));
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
                        "Name",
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
                    if !cfg!(target_os = "android") {
                        button_sel(
                            b,
                            f,
                            "Type",
                            None,
                            UiAct::Create(CreateAct::Focus(i)),
                            BtnKind::Quiet,
                            true,
                            focused,
                        );
                    }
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
        let gear: Vec<String> = hero
            .weapons
            .iter()
            .chain(hero.armor.iter())
            .chain(hero.chips.iter())
            .chain(hero.implants.iter())
            .map(|it| it.name())
            .collect();
        card.spawn(text(f, hero.archetype.blurb(), SMALL - 1.0, SHADE));
        card.spawn(text(f, format!("Gear: {}", gear.join(", ")), SMALL, INK));
        card.spawn(Node {
            flex_grow: 1.0,
            ..default()
        });

        card.spawn(row()).with_children(|b| {
            button(
                b,
                f,
                format!("Class: {}", hero.archetype.name()),
                Some(hero.archetype.blurb()),
                UiAct::Create(CreateAct::Archetype(i)),
                BtnKind::Quiet,
                true,
            );
            button(
                b,
                f,
                "Reroll",
                None,
                UiAct::Create(CreateAct::Reroll(i)),
                BtnKind::Normal,
                true,
            );
        });
    });
}
