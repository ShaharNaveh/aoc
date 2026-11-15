use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet, HashSet},
    num::NonZeroUsize,
    ops::{Add, Deref, DerefMut, Not, Sub, SubAssign},
};

use util::{Day, aoc_main};

struct Day22;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
struct Damage(NonZeroUsize);

impl Damage {
    const fn new(value: usize) -> Option<Self> {
        if let Some(v) = NonZeroUsize::new(value) {
            Some(Self(v))
        } else {
            None
        }
    }

    unsafe fn new_unchecked(value: usize) -> Self {
        Self(
            // SAFEY: Forwarded from caller.
            unsafe { NonZeroUsize::new_unchecked(value) },
        )
    }
}

impl Deref for Damage {
    type Target = NonZeroUsize;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<NonZeroUsize> for Damage {
    fn from(value: NonZeroUsize) -> Self {
        Self(value)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct HitPoints(NonZeroUsize);

impl HitPoints {
    const fn new(value: usize) -> Option<Self> {
        if let Some(v) = NonZeroUsize::new(value) {
            Some(Self(v))
        } else {
            None
        }
    }
}

impl Add<HitPoints> for HitPoints {
    type Output = Self;

    fn add(self, rhs: HitPoints) -> Self::Output {
        Self(
            // SAFETY: Adding two NonZeroUsize is safe.
            unsafe { NonZeroUsize::new_unchecked(self.get() + rhs.get()) },
        )
    }
}

impl Deref for HitPoints {
    type Target = NonZeroUsize;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<NonZeroUsize> for HitPoints {
    fn from(value: NonZeroUsize) -> Self {
        Self(value)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, PartialOrd, Ord)]
enum Health {
    Dead,
    Alive { hp: HitPoints },
}

impl Add<HitPoints> for Health {
    type Output = Self;

    fn add(self, rhs: HitPoints) -> Self::Output {
        match self {
            Self::Dead => panic!("cannot heal the dead"),
            Self::Alive { hp } => Self::Alive { hp: hp + rhs },
        }
    }
}

impl Sub<Damage> for Health {
    type Output = Self;

    fn sub(self, damage: Damage) -> Self::Output {
        match self {
            Self::Alive { hp } => NonZeroUsize::new(hp.get().saturating_sub(damage.get()))
                .map_or(Self::Dead, |new_hp| Self::Alive { hp: new_hp.into() }),
            Self::Dead => Self::Dead,
        }
    }
}

impl SubAssign<Damage> for Health {
    fn sub_assign(&mut self, rhs: Damage) {
        *self = *self - rhs;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Boss {
    hp: Health,
    damage: Damage,
}

impl From<&str> for Boss {
    fn from(value: &str) -> Self {
        let nums = value
            .split_ascii_whitespace()
            .filter_map(|s| s.parse::<NonZeroUsize>().ok())
            .collect::<Vec<_>>();

        Self {
            hp: Health::Alive { hp: nums[0].into() },
            damage: nums[1].into(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Player {
    mana: usize,
    hp: Health,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            mana: 500,
            hp: Health::Alive {
                hp: NonZeroUsize::new(50).unwrap().into(),
            },
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
struct SpellSpec {
    cost: usize,
    damage: Option<Damage>,
    heal: Option<HitPoints>,
    effect: Option<Effect>,
}

#[derive(Clone, Debug)]
struct Spells(HashSet<SpellSpec>);

impl Deref for Spells {
    type Target = HashSet<SpellSpec>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Default for Spells {
    fn default() -> Self {
        Self(HashSet::from([
            // Magic Missile
            SpellSpec {
                cost: 53,
                damage: Damage::new(4),
                heal: None,
                effect: None,
            },
            // Drain
            SpellSpec {
                cost: 73,
                damage: Damage::new(2),
                heal: HitPoints::new(2),
                effect: None,
            },
            // Shield
            SpellSpec {
                cost: 113,
                damage: None,
                heal: None,
                effect: Some(Effect::Shield),
            },
            // Poison
            SpellSpec {
                cost: 173,
                damage: None,
                heal: None,
                effect: Some(Effect::Poison),
            },
            // Recharge
            SpellSpec {
                cost: 229,
                damage: None,
                heal: None,
                effect: Some(Effect::Recharge),
            },
        ]))
    }
}

#[derive(Clone, Copy, Debug, Hash, Eq, Ord, PartialEq, PartialOrd)]
enum Effect {
    Shield,
    Poison,
    Recharge,
}

impl Effect {
    const fn duration(self) -> usize {
        match self {
            Self::Shield => 6,
            Self::Poison => 6,
            Self::Recharge => 5,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Effects(BTreeMap<Effect, usize>);

impl Deref for Effects {
    type Target = BTreeMap<Effect, usize>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Effects {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Entity {
    Player,
    Boss,
}

impl Not for Entity {
    type Output = Self;

    fn not(self) -> Self::Output {
        match self {
            Self::Player => Self::Boss,
            Self::Boss => Self::Player,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
struct Game {
    mana_spent: usize,
    player: Player,
    boss_health: Health,
    turn: Entity,
    effects: Effects,
}

impl PartialOrd for Game {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Game {
    fn cmp(&self, other: &Self) -> Ordering {
        self.mana_spent
            .cmp(&other.mana_spent)
            .then_with(|| self.turn.cmp(&other.turn))
            .then_with(|| self.player.mana.cmp(&other.player.mana).reverse())
            .then_with(|| self.boss_health.cmp(&other.boss_health))
            .then_with(|| self.player.hp.cmp(&other.player.hp))
            .then_with(|| self.effects.cmp(&other.effects))
    }
}

impl Game {
    fn new(player: Player, boss: Boss) -> Self {
        Self {
            mana_spent: 0,
            player: player,
            boss_health: boss.hp,
            turn: Entity::Player,
            effects: Effects::default(),
        }
    }

    fn play(player: Player, boss: Boss, hard_mode: bool) -> usize {
        let spells = Spells::default();
        let mut states = BTreeSet::from([Self::new(player, boss)]);

        while let Some(state) = states.pop_first() {
            let Self {
                mut player,
                mana_spent,
                mut boss_health,
                turn,
                mut effects,
            } = state;

            let mut armor = 0;
            let mut new_effects = Effects::default();
            for (&effect, &duration) in effects.iter() {
                debug_assert_ne!(duration, 0);

                match effect {
                    Effect::Shield => armor = 7,
                    Effect::Poison => {
                        // SAFETY: 3 is non zero.
                        boss_health -= unsafe { Damage::new_unchecked(3) };
                    }
                    Effect::Recharge => player.mana = player.mana.checked_add(101).unwrap(),
                }

                let new_duration = duration - 1;

                if new_duration == 0 {
                    continue;
                }

                new_effects.insert(effect, new_duration);
            }

            effects = new_effects;

            if boss_health == Health::Dead {
                return mana_spent;
            }

            let nturn = !turn;
            match turn {
                Entity::Boss => {
                    player.hp -=
                        Damage::new(boss.damage.get().checked_sub(armor).unwrap()).unwrap();

                    if player.hp == Health::Dead {
                        continue;
                    }

                    states.insert(Self {
                        mana_spent,
                        player,
                        turn: nturn,
                        boss_health,
                        effects,
                    });
                }
                Entity::Player => {
                    if hard_mode {
                        // SAFTY: 1 is never zero.
                        player.hp -= unsafe { Damage::new_unchecked(1) };

                        if player.hp == Health::Dead {
                            continue;
                        }
                    }
                    for spell in spells.iter() {
                        if player.mana < spell.cost {
                            continue;
                        }

                        if spell
                            .effect
                            .is_some_and(|effect| effects.contains_key(&effect))
                        {
                            continue;
                        }

                        let nboss_health = spell
                            .damage
                            .map_or(boss_health, |damage| boss_health - damage);

                        let mut nplayer = player;
                        nplayer.mana -= spell.cost;
                        nplayer.hp = spell.heal.map_or(nplayer.hp, |heal| nplayer.hp + heal);

                        let mut neffects = effects.clone();

                        if let Some(effect) = spell.effect {
                            debug_assert!(!neffects.contains_key(&effect));

                            neffects.insert(effect, effect.duration());
                        }

                        states.insert(Self {
                            boss_health: nboss_health,
                            turn: nturn,
                            mana_spent: mana_spent + spell.cost,
                            player: nplayer,
                            effects: neffects,
                        });
                    }
                }
            }
        }

        panic!("Could not defeat the boss")
    }
}

impl Day for Day22 {
    type Parsed = Boss;

    fn parse(input: &str) -> Self::Parsed {
        input.into()
    }

    fn part1(input: &Self::Parsed) -> usize {
        Game::play(Player::default(), *input, false)
    }

    fn part2(input: &Self::Parsed) -> usize {
        Game::play(Player::default(), *input, true)
    }
}

aoc_main!(Day22);
