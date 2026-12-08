use std::collections::{HashMap, VecDeque};
use std::io::IsTerminal;
use std::{env, matches, process};

use indicatif::{ProgressBar, ProgressStyle};
use rand::prelude::{RngExt, SeedableRng, SliceRandom, StdRng};
use rayon::prelude::{ParallelIterator, ParallelSlice};

const GRAY: &str = "\x1b[38;5;244m";
const RESET: &str = "\x1b[0m";
const PROPERTY_SETS: [PropertySet; 8] = [
    PropertySet::Brown,
    PropertySet::LightBlue,
    PropertySet::Pink,
    PropertySet::Orange,
    PropertySet::Red,
    PropertySet::Yellow,
    PropertySet::Green,
    PropertySet::DarkBlue,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PropertySet {
    Brown,
    LightBlue,
    Pink,
    Orange,
    Red,
    Yellow,
    Green,
    DarkBlue,
}

impl PropertySet {
    fn name(self) -> &'static str {
        match self {
            Self::Brown => "Brown",
            Self::LightBlue => "Light Blue",
            Self::Pink => "Pink",
            Self::Orange => "Orange",
            Self::Red => "Red",
            Self::Yellow => "Yellow",
            Self::Green => "Green",
            Self::DarkBlue => "Dark Blue",
        }
    }

    fn terminal_color(self) -> &'static str {
        match self {
            Self::Brown => "\x1b[38;5;130m",
            Self::LightBlue => "\x1b[38;5;153m",
            Self::Pink => "\x1b[38;5;213m",
            Self::Orange => "\x1b[38;5;208m",
            Self::Red => "\x1b[38;5;196m",
            Self::Yellow => "\x1b[38;5;226m",
            Self::Green => "\x1b[38;5;40m",
            Self::DarkBlue => "\x1b[38;5;21m",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SpaceEffect {
    DrawChance,
    DrawCommunityChest,
    GoToJail,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PropertyEconomics {
    purchase_cost: u32,
    house_cost: u32,
    base_rent: u32,
    hotel_rent: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Space {
    Go,
    Property {
        name: &'static str,
        property_set: PropertySet,
        economics: PropertyEconomics,
    },
    Special {
        name: &'static str,
        effect: Option<SpaceEffect>,
    },
    Railroad {
        name: &'static str,
    },
    Utility {
        name: &'static str,
    },
}

impl Space {
    fn name(self) -> &'static str {
        match self {
            Self::Go => "Go",
            Self::Property { name, .. } => name,
            Self::Special { name, .. } => name,
            Self::Railroad { name } | Self::Utility { name } => name,
        }
    }

    fn terminal_color(self) -> &'static str {
        match self {
            Self::Property { property_set, .. } => property_set.terminal_color(),
            _ => GRAY,
        }
    }

    fn effect(self) -> Option<SpaceEffect> {
        match self {
            Self::Special { effect, .. } => effect,
            _ => None,
        }
    }
}

const BOARD: [Space; 40] = [
    Space::Go,
    Space::Property {
        name: "Mediterranean Avenue",
        property_set: PropertySet::Brown,
        economics: PropertyEconomics {
            purchase_cost: 60,
            house_cost: 50,
            base_rent: 2,
            hotel_rent: 250,
        },
    },
    Space::Special {
        name: "Community Chest",
        effect: Some(SpaceEffect::DrawCommunityChest),
    },
    Space::Property {
        name: "Baltic Avenue",
        property_set: PropertySet::Brown,
        economics: PropertyEconomics {
            purchase_cost: 60,
            house_cost: 50,
            base_rent: 4,
            hotel_rent: 450,
        },
    },
    Space::Special {
        name: "Income Tax",
        effect: None,
    },
    Space::Railroad {
        name: "Reading Railroad",
    },
    Space::Property {
        name: "Oriental Avenue",
        property_set: PropertySet::LightBlue,
        economics: PropertyEconomics {
            purchase_cost: 100,
            house_cost: 50,
            base_rent: 6,
            hotel_rent: 550,
        },
    },
    Space::Special {
        name: "Chance",
        effect: Some(SpaceEffect::DrawChance),
    },
    Space::Property {
        name: "Vermont Avenue",
        property_set: PropertySet::LightBlue,
        economics: PropertyEconomics {
            purchase_cost: 100,
            house_cost: 50,
            base_rent: 6,
            hotel_rent: 550,
        },
    },
    Space::Property {
        name: "Connecticut Avenue",
        property_set: PropertySet::LightBlue,
        economics: PropertyEconomics {
            purchase_cost: 120,
            house_cost: 50,
            base_rent: 8,
            hotel_rent: 600,
        },
    },
    Space::Special {
        name: "Jail / Just Visiting",
        effect: None,
    },
    Space::Property {
        name: "St. Charles Place",
        property_set: PropertySet::Pink,
        economics: PropertyEconomics {
            purchase_cost: 140,
            house_cost: 100,
            base_rent: 10,
            hotel_rent: 750,
        },
    },
    Space::Utility {
        name: "Electric Company",
    },
    Space::Property {
        name: "States Avenue",
        property_set: PropertySet::Pink,
        economics: PropertyEconomics {
            purchase_cost: 140,
            house_cost: 100,
            base_rent: 10,
            hotel_rent: 750,
        },
    },
    Space::Property {
        name: "Virginia Avenue",
        property_set: PropertySet::Pink,
        economics: PropertyEconomics {
            purchase_cost: 160,
            house_cost: 100,
            base_rent: 12,
            hotel_rent: 800,
        },
    },
    Space::Railroad {
        name: "Pennsylvania Railroad",
    },
    Space::Property {
        name: "St. James Place",
        property_set: PropertySet::Orange,
        economics: PropertyEconomics {
            purchase_cost: 180,
            house_cost: 100,
            base_rent: 14,
            hotel_rent: 900,
        },
    },
    Space::Special {
        name: "Community Chest",
        effect: Some(SpaceEffect::DrawCommunityChest),
    },
    Space::Property {
        name: "Tennessee Avenue",
        property_set: PropertySet::Orange,
        economics: PropertyEconomics {
            purchase_cost: 180,
            house_cost: 100,
            base_rent: 14,
            hotel_rent: 900,
        },
    },
    Space::Property {
        name: "New York Avenue",
        property_set: PropertySet::Orange,
        economics: PropertyEconomics {
            purchase_cost: 200,
            house_cost: 100,
            base_rent: 16,
            hotel_rent: 1000,
        },
    },
    Space::Special {
        name: "Free Parking",
        effect: None,
    },
    Space::Property {
        name: "Kentucky Avenue",
        property_set: PropertySet::Red,
        economics: PropertyEconomics {
            purchase_cost: 220,
            house_cost: 150,
            base_rent: 18,
            hotel_rent: 1050,
        },
    },
    Space::Special {
        name: "Chance",
        effect: Some(SpaceEffect::DrawChance),
    },
    Space::Property {
        name: "Indiana Avenue",
        property_set: PropertySet::Red,
        economics: PropertyEconomics {
            purchase_cost: 220,
            house_cost: 150,
            base_rent: 18,
            hotel_rent: 1050,
        },
    },
    Space::Property {
        name: "Illinois Avenue",
        property_set: PropertySet::Red,
        economics: PropertyEconomics {
            purchase_cost: 240,
            house_cost: 150,
            base_rent: 20,
            hotel_rent: 1100,
        },
    },
    Space::Railroad {
        name: "B. & O. Railroad",
    },
    Space::Property {
        name: "Atlantic Avenue",
        property_set: PropertySet::Yellow,
        economics: PropertyEconomics {
            purchase_cost: 260,
            house_cost: 150,
            base_rent: 22,
            hotel_rent: 1150,
        },
    },
    Space::Property {
        name: "Ventnor Avenue",
        property_set: PropertySet::Yellow,
        economics: PropertyEconomics {
            purchase_cost: 260,
            house_cost: 150,
            base_rent: 22,
            hotel_rent: 1150,
        },
    },
    Space::Utility {
        name: "Water Works",
    },
    Space::Property {
        name: "Marvin Gardens",
        property_set: PropertySet::Yellow,
        economics: PropertyEconomics {
            purchase_cost: 280,
            house_cost: 150,
            base_rent: 24,
            hotel_rent: 1200,
        },
    },
    Space::Special {
        name: "Go To Jail",
        effect: Some(SpaceEffect::GoToJail),
    },
    Space::Property {
        name: "Pacific Avenue",
        property_set: PropertySet::Green,
        economics: PropertyEconomics {
            purchase_cost: 300,
            house_cost: 200,
            base_rent: 26,
            hotel_rent: 1275,
        },
    },
    Space::Property {
        name: "North Carolina Avenue",
        property_set: PropertySet::Green,
        economics: PropertyEconomics {
            purchase_cost: 300,
            house_cost: 200,
            base_rent: 26,
            hotel_rent: 1275,
        },
    },
    Space::Special {
        name: "Community Chest",
        effect: Some(SpaceEffect::DrawCommunityChest),
    },
    Space::Property {
        name: "Pennsylvania Avenue",
        property_set: PropertySet::Green,
        economics: PropertyEconomics {
            purchase_cost: 320,
            house_cost: 200,
            base_rent: 28,
            hotel_rent: 1400,
        },
    },
    Space::Railroad { name: "Short Line" },
    Space::Special {
        name: "Chance",
        effect: Some(SpaceEffect::DrawChance),
    },
    Space::Property {
        name: "Park Place",
        property_set: PropertySet::DarkBlue,
        economics: PropertyEconomics {
            purchase_cost: 350,
            house_cost: 200,
            base_rent: 35,
            hotel_rent: 1500,
        },
    },
    Space::Special {
        name: "Luxury Tax",
        effect: None,
    },
    Space::Property {
        name: "Boardwalk",
        property_set: PropertySet::DarkBlue,
        economics: PropertyEconomics {
            purchase_cost: 400,
            house_cost: 200,
            base_rent: 50,
            hotel_rent: 2000,
        },
    },
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PropertySetEconomics {
    purchase_cost: u32,
    house_cost_total: u32,
    max_hotel_rent: u32,
}

fn property_set_economics(property_set: PropertySet) -> PropertySetEconomics {
    BOARD
        .iter()
        .filter_map(|space| match space {
            Space::Property {
                property_set: set,
                economics:
                    PropertyEconomics {
                        purchase_cost,
                        house_cost,
                        hotel_rent,
                        ..
                    },
                ..
            } if *set == property_set => Some(PropertySetEconomics {
                purchase_cost: *purchase_cost,
                house_cost_total: *house_cost,
                max_hotel_rent: *hotel_rent,
            }),
            _ => None,
        })
        .fold(PropertySetEconomics::default(), |mut total, property| {
            total.purchase_cost += property.purchase_cost;
            total.house_cost_total += property.house_cost_total;
            total.max_hotel_rent = total.max_hotel_rent.max(property.max_hotel_rent);
            total
        })
}

fn property_hotel_development_cost(property_set: PropertySet, hotel_cost: u32) -> u32 {
    let economics = property_set_economics(property_set);
    economics.purchase_cost + 4 * economics.house_cost_total + hotel_cost
}

fn complete_set_hotel_cost(property_set: PropertySet) -> u32 {
    let economics = property_set_economics(property_set);
    economics.purchase_cost + 5 * economics.house_cost_total
}

fn compact_amount(amount: f64) -> String {
    let units: [(u64, &str); 4] = [
        (1_000_000_000_000, "T"),
        (1_000_000_000, "B"),
        (1_000_000, "M"),
        (1_000, "K"),
    ];

    for (scale, suffix) in units {
        if amount >= scale as f64 {
            let scaled = amount / scale as f64;
            if scaled >= 999.95
                && let Some((next_scale, next_suffix)) = units
                    .iter()
                    .rev()
                    .find(|(next_scale, _)| *next_scale > scale)
            {
                return format!("{:.1}{next_suffix}", amount / *next_scale as f64);
            }
            return format!("{scaled:.1}{suffix}");
        }
    }

    if amount.fract() == 0.0 {
        format!("{amount:.0}")
    } else {
        format!("{amount:.1}")
    }
}

fn cost_to_rent_ratio(cost: u64, rent: f64) -> String {
    if rent == 0.0 {
        "N/A".to_string()
    } else if cost as f64 >= rent {
        format!("{:.2}:1", cost as f64 / rent)
    } else {
        format!("1:{:.1}", rent / cost as f64)
    }
}

#[derive(Clone, Copy)]
enum Card {
    Stay,
    MoveTo(usize),
    NextRailroad,
    NextUtility,
    BackThree,
    GoToJail,
    GetOutOfJailFree,
}

struct Deck {
    cards: VecDeque<Card>,
    get_out_card_held: bool,
}

impl Deck {
    fn shuffled(mut cards: Vec<Card>, random: &mut StdRng) -> Self {
        cards.shuffle(random);
        Self {
            cards: cards.into(),
            get_out_card_held: false,
        }
    }

    fn draw(&mut self) -> Card {
        let card = self.cards.pop_front().expect("card decks are never empty");
        if matches!(card, Card::GetOutOfJailFree) {
            self.get_out_card_held = true;
        } else {
            self.cards.push_back(card);
        }
        card
    }

    fn return_get_out_card(&mut self) {
        if self.get_out_card_held {
            self.get_out_card_held = false;
            self.cards.push_back(Card::GetOutOfJailFree);
        }
    }
}

#[derive(Clone, Copy)]
struct DiceRoll(usize, usize);

impl DiceRoll {
    fn total(self) -> usize {
        self.0 + self.1
    }

    fn is_doubles(self) -> bool {
        self.0 == self.1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RollOutcome {
    EndTurn,
    RollAgain,
}

struct Board {
    spaces: [Space; 40],
    chance: Deck,
    community_chest: Deck,
    position: usize,
    in_jail: bool,
    jail_attempts: u8,
    has_chance_get_out_card: bool,
    has_chest_get_out_card: bool,
    landing_counts: [u64; 40],
    landings: u64,
}

impl Board {
    fn new(random: &mut StdRng) -> Self {
        let chance = Deck::shuffled(
            vec![
                Card::MoveTo(0),
                Card::MoveTo(24),
                Card::MoveTo(11),
                Card::NextUtility,
                Card::NextRailroad,
                Card::NextRailroad,
                Card::MoveTo(5),
                Card::BackThree,
                Card::GoToJail,
                Card::MoveTo(39),
                Card::GetOutOfJailFree,
                Card::Stay,
                Card::Stay,
                Card::Stay,
                Card::Stay,
                Card::Stay,
            ],
            random,
        );
        let community_chest = Deck::shuffled(
            vec![
                Card::MoveTo(0),
                Card::GoToJail,
                Card::GetOutOfJailFree,
                Card::Stay,
                Card::Stay,
                Card::Stay,
                Card::Stay,
                Card::Stay,
                Card::Stay,
                Card::Stay,
                Card::Stay,
                Card::Stay,
                Card::Stay,
                Card::Stay,
                Card::Stay,
                Card::Stay,
            ],
            random,
        );

        Self {
            spaces: BOARD,
            chance,
            community_chest,
            position: 0,
            in_jail: false,
            jail_attempts: 0,
            has_chance_get_out_card: false,
            has_chest_get_out_card: false,
            landing_counts: [0; 40],
            landings: 0,
        }
    }

    fn apply_roll(&mut self, roll: DiceRoll, doubles_in_turn: u8) -> RollOutcome {
        if self.in_jail && self.take_get_out_card() {
            self.in_jail = false;
            self.jail_attempts = 0;
        }

        if self.in_jail {
            if !roll.is_doubles() && self.jail_attempts < 2 {
                self.jail_attempts += 1;
                return RollOutcome::EndTurn;
            }

            self.in_jail = false;
            self.jail_attempts = 0;
            self.move_and_record(roll.total());
            return RollOutcome::EndTurn;
        }

        if roll.is_doubles() && doubles_in_turn == 3 {
            self.send_to_jail();
            return RollOutcome::EndTurn;
        }

        self.move_and_record(roll.total());
        if roll.is_doubles() && !self.in_jail {
            RollOutcome::RollAgain
        } else {
            RollOutcome::EndTurn
        }
    }

    fn record_landing(&mut self, position: usize) {
        self.landing_counts[position] += 1;
        self.landings += 1;
    }

    fn resolve_landing(&mut self, mut position: usize) -> (usize, bool) {
        loop {
            let card = match self.spaces[position].effect() {
                Some(SpaceEffect::GoToJail) => return (10, true),
                Some(SpaceEffect::DrawCommunityChest) => Some(self.community_chest.draw()),
                Some(SpaceEffect::DrawChance) => Some(self.chance.draw()),
                None => None,
            };

            match card {
                Some(Card::Stay) | None => return (position, false),
                Some(Card::MoveTo(destination)) => position = destination,
                Some(Card::NextRailroad) => {
                    position = next_square(position, &[5, 15, 25, 35]);
                }
                Some(Card::NextUtility) => {
                    position = next_square(position, &[12, 28]);
                }
                Some(Card::BackThree) => position = (position + 40 - 3) % 40,
                Some(Card::GoToJail) => return (10, true),
                Some(Card::GetOutOfJailFree) => {
                    match self.spaces[position].effect() {
                        Some(SpaceEffect::DrawCommunityChest) => self.has_chest_get_out_card = true,
                        Some(SpaceEffect::DrawChance) => self.has_chance_get_out_card = true,
                        _ => unreachable!("Get Out of Jail Free cards come from card spaces"),
                    }
                    return (position, false);
                }
            }
        }
    }

    fn take_get_out_card(&mut self) -> bool {
        if self.has_chance_get_out_card {
            self.has_chance_get_out_card = false;
            self.chance.return_get_out_card();
            true
        } else if self.has_chest_get_out_card {
            self.has_chest_get_out_card = false;
            self.community_chest.return_get_out_card();
            true
        } else {
            false
        }
    }

    fn send_to_jail(&mut self) {
        self.position = 10;
        self.in_jail = true;
        self.jail_attempts = 0;
        self.record_landing(self.position);
    }

    fn move_and_record(&mut self, spaces: usize) {
        let destination = (self.position + spaces) % self.spaces.len();
        let (position, sent_to_jail) = self.resolve_landing(destination);
        self.position = position;
        self.in_jail = sent_to_jail;
        self.record_landing(position);
    }
}

struct SimulationResults {
    landing_counts: [u128; 40],
    landings: u128,
    games: u64,
    property_rent_histograms: [HashMap<u128, u64>; 40],
    unupgraded_property_rent_histograms: [HashMap<u128, u64>; 40],
    set_rent_histograms: [HashMap<u128, u64>; 8],
}

impl Default for SimulationResults {
    fn default() -> Self {
        Self {
            landing_counts: [0; 40],
            landings: 0,
            games: 0,
            property_rent_histograms: std::array::from_fn(|_| HashMap::new()),
            unupgraded_property_rent_histograms: std::array::from_fn(|_| HashMap::new()),
            set_rent_histograms: std::array::from_fn(|_| HashMap::new()),
        }
    }
}

impl SimulationResults {
    fn record_game(&mut self, board: &Board) {
        self.landings += u128::from(board.landings);
        for (total, count) in self.landing_counts.iter_mut().zip(board.landing_counts) {
            *total += u128::from(count);
        }
        self.games += 1;

        for (index, space) in BOARD.iter().enumerate() {
            if let Space::Property { economics, .. } = space {
                let rent =
                    u128::from(board.landing_counts[index]) * u128::from(economics.hotel_rent);
                *self.property_rent_histograms[index]
                    .entry(rent)
                    .or_default() += 1;
                let unupgraded_rent =
                    u128::from(board.landing_counts[index]) * u128::from(economics.base_rent);
                *self.unupgraded_property_rent_histograms[index]
                    .entry(unupgraded_rent)
                    .or_default() += 1;
            }
        }

        for (set_index, set) in PROPERTY_SETS.iter().enumerate() {
            let rent = BOARD
                .iter()
                .zip(board.landing_counts.iter())
                .map(|(space, count)| match space {
                    Space::Property {
                        property_set,
                        economics,
                        ..
                    } if property_set == set => {
                        u128::from(*count) * u128::from(economics.hotel_rent)
                    }
                    _ => 0,
                })
                .sum();
            *self.set_rent_histograms[set_index].entry(rent).or_default() += 1;
        }
    }

    fn merge(&mut self, other: Self) {
        self.landings += other.landings;
        for (total, count) in self.landing_counts.iter_mut().zip(other.landing_counts) {
            *total += count;
        }
        self.games += other.games;

        for (total, source) in self
            .property_rent_histograms
            .iter_mut()
            .zip(other.property_rent_histograms)
        {
            for (rent, count) in source {
                *total.entry(rent).or_default() += count;
            }
        }
        for (total, source) in self
            .unupgraded_property_rent_histograms
            .iter_mut()
            .zip(other.unupgraded_property_rent_histograms)
        {
            for (rent, count) in source {
                *total.entry(rent).or_default() += count;
            }
        }
        for (total, source) in self
            .set_rent_histograms
            .iter_mut()
            .zip(other.set_rent_histograms)
        {
            for (rent, count) in source {
                *total.entry(rent).or_default() += count;
            }
        }
    }

    fn landings_for_set(&self, set: PropertySet) -> u128 {
        BOARD
            .iter()
            .zip(self.landing_counts.iter())
            .filter_map(|(space, count)| match space {
                Space::Property { property_set, .. } if *property_set == set => Some(*count),
                _ => None,
            })
            .sum()
    }

    fn rent_generated_for_set(&self, set: PropertySet) -> u128 {
        BOARD
            .iter()
            .zip(self.landing_counts.iter())
            .map(|(space, count)| match space {
                Space::Property {
                    property_set,
                    economics,
                    ..
                } if *property_set == set => *count * u128::from(economics.hotel_rent),
                _ => 0,
            })
            .sum()
    }

    fn median_property_rent(&self, index: usize) -> Option<f64> {
        median_from_histogram(&self.property_rent_histograms[index], self.games)
    }

    fn median_unupgraded_property_rent(&self, index: usize) -> Option<f64> {
        median_from_histogram(&self.unupgraded_property_rent_histograms[index], self.games)
    }

    fn median_set_rent(&self, set_index: usize) -> Option<f64> {
        median_from_histogram(&self.set_rent_histograms[set_index], self.games)
    }
}

fn median_from_histogram(histogram: &HashMap<u128, u64>, sample_count: u64) -> Option<f64> {
    if sample_count == 0 {
        return None;
    }

    let mut values: Vec<_> = histogram.iter().collect();
    values.sort_unstable_by_key(|(rent, _)| **rent);

    let lower_position = (sample_count - 1) / 2;
    let upper_position = sample_count / 2;
    let mut lower_value = None;
    let mut upper_value = None;
    let mut cumulative_count = 0;

    for (rent, count) in values {
        cumulative_count += *count;
        if lower_value.is_none() && lower_position < cumulative_count {
            lower_value = Some(*rent as f64);
        }
        if upper_position < cumulative_count {
            upper_value = Some(*rent as f64);
            break;
        }
    }

    Some((lower_value? + upper_value?) / 2.0)
}

struct Game {
    random: StdRng,
    board: Board,
    sides: usize,
}

impl Game {
    fn new(seed: u64, sides: usize) -> Self {
        let mut random = StdRng::seed_from_u64(seed);
        let board = Board::new(&mut random);
        Self {
            random,
            board,
            sides,
        }
    }

    fn roll(&mut self) -> DiceRoll {
        DiceRoll(
            self.random.random_range(1..=self.sides),
            self.random.random_range(1..=self.sides),
        )
    }

    fn take_turn(&mut self) {
        let mut doubles_in_turn = 0;
        loop {
            let roll = self.roll();
            if roll.is_doubles() {
                doubles_in_turn += 1;
            }
            if self.board.apply_roll(roll, doubles_in_turn) == RollOutcome::EndTurn {
                break;
            }
        }
    }
}

fn next_square(position: usize, candidates: &[usize]) -> usize {
    candidates
        .iter()
        .copied()
        .find(|candidate| *candidate > position)
        .unwrap_or(candidates[0])
}

struct Options {
    turns_per_game: u64,
    games: u64,
    sides: usize,
    seed: u64,
}

fn parse_options() -> Result<Option<Options>, String> {
    let mut turns_per_game = 100;
    let mut games = 100_000;
    let mut sides = 6;
    let mut seed = rand::random();

    let mut arguments = env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "--help" | "-h" => return Ok(None),
            "--turns" => {
                turns_per_game = arguments
                    .next()
                    .ok_or("--turns requires a positive integer")?
                    .parse()
                    .map_err(|_| "--turns requires a positive integer")?;
                if turns_per_game == 0 {
                    return Err("--turns must be greater than zero".to_string());
                }
            }
            "--games" => {
                games = arguments
                    .next()
                    .ok_or("--games requires a positive integer")?
                    .parse()
                    .map_err(|_| "--games requires a positive integer")?;
                if games == 0 {
                    return Err("--games must be greater than zero".to_string());
                }
            }
            "--sides" => {
                sides = arguments
                    .next()
                    .ok_or("--sides requires an integer from 2 to 1000")?
                    .parse()
                    .map_err(|_| "--sides requires an integer from 2 to 1000")?;
                if !(2..=1000).contains(&sides) {
                    return Err("--sides must be between 2 and 1000".to_string());
                }
            }
            "--seed" => {
                seed = arguments
                    .next()
                    .ok_or("--seed requires an unsigned integer")?
                    .parse()
                    .map_err(|_| "--seed requires an unsigned integer")?;
            }
            _ => return Err(format!("unknown argument: {argument}")),
        }
    }

    Ok(Some(Options {
        turns_per_game,
        games,
        sides,
        seed,
    }))
}

fn print_help() {
    println!(
        "Monte Carlo Monopoly landing simulator\n\
         \n\
         Usage: monte-opoly [OPTIONS]\n\
         \n\
         Options:\n\
           --turns <N>   Player turns per game (default: 100)\n\
           --games <N>   Number of independent games to simulate (default: 100000)\n\
           --sides <N>   Number of sides on each die (default: 6)\n\
           --seed <N>    Random seed for reproducible results\n\
           -h, --help    Show this help"
    );
}

fn main() {
    let options = match parse_options() {
        Ok(Some(options)) => options,
        Ok(None) => {
            print_help();
            return;
        }
        Err(message) => {
            eprintln!("Error: {message}\nRun with --help for usage.");
            process::exit(2);
        }
    };

    const GAME_SEED_BATCH_SIZE: u64 = 100_000;
    const GAMES_PER_PARALLEL_TASK: usize = 512;
    let mut game_seeds = StdRng::seed_from_u64(options.seed);
    let mut results = SimulationResults::default();
    let progress = ProgressBar::new(options.games);
    progress.set_style(
        ProgressStyle::with_template(
            "{spinner:.green} [{elapsed_precise}] [{wide_bar:.cyan/blue}] {pos}/{len} games ({eta}) {msg}",
        )
        .expect("static progress bar template is valid")
        .progress_chars("#>-"),
    );
    progress.set_message("simulating games");
    let mut games_remaining = options.games;
    while games_remaining > 0 {
        let batch_size = games_remaining.min(GAME_SEED_BATCH_SIZE);
        let game_seeds: Vec<u64> = (0..batch_size)
            .map(|_| game_seeds.random_range(0..u64::MAX))
            .collect();
        let batch_results: Vec<SimulationResults> = game_seeds
            .par_chunks(GAMES_PER_PARALLEL_TASK)
            .map(|seeds| {
                let mut results = SimulationResults::default();
                for &game_seed in seeds {
                    let mut game = Game::new(game_seed, options.sides);
                    for _ in 0..options.turns_per_game {
                        game.take_turn();
                    }
                    results.record_game(&game.board);
                    progress.inc(1);
                }
                results
            })
            .collect();
        for batch in batch_results {
            results.merge(batch);
        }
        games_remaining -= batch_size;
    }
    progress.finish_with_message("done");
    if std::io::stderr().is_terminal() {
        eprintln!();
    }

    let total_turns = u128::from(options.games) * u128::from(options.turns_per_game);
    println!(
        "Simulated {} games ({} turns per game; {} total turns; {} landings), {}-sided dice, Rayon workers: {}, seed {}",
        options.games,
        options.turns_per_game,
        total_turns,
        results.landings,
        options.sides,
        rayon::current_num_threads(),
        options.seed
    );
    println!(
        "{:<3} {:<28} {:>12} {:>12}",
        "#", "Square", "Landings", "Percent"
    );
    let color_output = std::io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none();
    for (index, (space, count)) in BOARD.iter().zip(results.landing_counts.iter()).enumerate() {
        let percentage = *count as f64 / results.landings as f64 * 100.0;
        if color_output {
            println!(
                "{}{index:<3} {:<28} {:>12} {percentage:>11.3}%{RESET}",
                space.terminal_color(),
                space.name(),
                count
            );
        } else {
            println!(
                "{index:<3} {:<28} {:>12} {percentage:>11.3}%",
                space.name(),
                count
            );
        }
    }

    println!();
    println!("Combined landing chance by color set");
    println!("{:<12} {:>12} {:>12}", "Color set", "Landings", "Chance");
    for property_set in PROPERTY_SETS {
        let count = results.landings_for_set(property_set);
        let percentage = count as f64 / results.landings as f64 * 100.0;
        if color_output {
            println!(
                "{}{:<12} {count:>12} {percentage:>11.3}%{RESET}",
                property_set.terminal_color(),
                property_set.name()
            );
        } else {
            println!(
                "{:<12} {count:>12} {percentage:>11.3}%",
                property_set.name()
            );
        }
    }

    println!();
    println!("Unupgraded property economics (base rent; no color-set bonus)");
    println!(
        "{:<26} {:<12} {:>12} {:>22} {:>24}",
        "Property", "Color set", "Base rent ($)", "Mean rent/game ($)", "Median rent/game ($)"
    );
    for (index, space) in BOARD.into_iter().enumerate() {
        if let Space::Property {
            name,
            property_set,
            economics,
        } = space
        {
            let mean_rent = compact_amount(
                (results.landing_counts[index] * u128::from(economics.base_rent)) as f64
                    / options.games as f64,
            );
            let median_rent = compact_amount(
                results
                    .median_unupgraded_property_rent(index)
                    .expect("every simulated game contributes an unupgraded rent sample"),
            );
            if color_output {
                println!(
                    "{}{name:<26} {:<12} {:>12} {:>22} {:>24}{RESET}",
                    property_set.terminal_color(),
                    property_set.name(),
                    economics.base_rent,
                    mean_rent,
                    median_rent,
                );
            } else {
                println!(
                    "{name:<26} {:<12} {:>12} {:>22} {:>24}",
                    property_set.name(),
                    economics.base_rent,
                    mean_rent,
                    median_rent,
                );
            }
        }
    }

    println!();
    println!("Hotel-level property economics (classic U.S. values)");
    println!(
        "{:<26} {:<12} {:>12} {:>15} {:>20} {:>22}",
        "Property",
        "Color set",
        "Hotel rent ($)",
        "Cost to hotel ($)",
        "Mean rent/game ($)",
        "Median rent/game ($)"
    );
    for (index, space) in BOARD.into_iter().enumerate() {
        if let Space::Property {
            name,
            property_set,
            economics,
            ..
        } = space
        {
            let cost = property_hotel_development_cost(property_set, economics.house_cost);
            let mean_rent = compact_amount(
                (results.landing_counts[index] * u128::from(economics.hotel_rent)) as f64
                    / options.games as f64,
            );
            let median_rent = compact_amount(
                results
                    .median_property_rent(index)
                    .expect("every simulated game contributes a rent sample"),
            );
            if color_output {
                println!(
                    "{}{name:<26} {:<12} {:>12} {cost:>15} {:>20} {:>22}{RESET}",
                    property_set.terminal_color(),
                    property_set.name(),
                    economics.hotel_rent,
                    mean_rent,
                    median_rent,
                );
            } else {
                println!(
                    "{name:<26} {:<12} {:>12} {cost:>15} {:>20} {:>22}",
                    property_set.name(),
                    economics.hotel_rent,
                    mean_rent,
                    median_rent,
                );
            }
        }
    }

    println!();
    println!("Complete color set economics");
    println!(
        "{:<12} {:>16} {:>18} {:>20} {:>20} {:>14} {:>16} {:>18}",
        "Color set",
        "Full set cost ($)",
        "Max hotel rent ($)",
        "Mean set rent/game ($)",
        "Median set rent/game ($)",
        "Cost:max-rent",
        "Cost:mean-rent",
        "Cost:median-rent"
    );
    for (set_index, property_set) in PROPERTY_SETS.into_iter().enumerate() {
        let economics = property_set_economics(property_set);
        let cost = complete_set_hotel_cost(property_set);
        let mean_rent = results.rent_generated_for_set(property_set) as f64 / options.games as f64;
        let median_rent = results
            .median_set_rent(set_index)
            .expect("every simulated game contributes a set rent sample");
        let max_rent_ratio =
            cost_to_rent_ratio(u64::from(cost), f64::from(economics.max_hotel_rent));
        let mean_rent_ratio = cost_to_rent_ratio(u64::from(cost), mean_rent);
        let median_rent_ratio = cost_to_rent_ratio(u64::from(cost), median_rent);
        let mean_rent = compact_amount(mean_rent);
        let median_rent = compact_amount(median_rent);
        if color_output {
            println!(
                "{}{:<12} {cost:>16} {:>18} {:>20} {:>20} {:>14} {:>16} {:>18}{RESET}",
                property_set.terminal_color(),
                property_set.name(),
                economics.max_hotel_rent,
                mean_rent,
                median_rent,
                max_rent_ratio,
                mean_rent_ratio,
                median_rent_ratio
            );
        } else {
            println!(
                "{:<12} {cost:>16} {:>18} {:>20} {:>20} {:>14} {:>16} {:>18}",
                property_set.name(),
                economics.max_hotel_rent,
                mean_rent,
                median_rent,
                max_rent_ratio,
                mean_rent_ratio,
                median_rent_ratio
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    #[test]
    fn seeded_random_generator_is_reproducible() {
        let mut first = StdRng::seed_from_u64(42);
        let mut second = StdRng::seed_from_u64(42);
        for _ in 0..10 {
            assert_eq!(
                first.random_range(0..u64::MAX),
                second.random_range(0..u64::MAX)
            );
        }
    }

    #[test]
    fn random_die_rolls_are_evenly_distributed() {
        let mut random = StdRng::seed_from_u64(8675309);
        let mut face_counts = [0; 6];
        for _ in 0..60_000 {
            let face = random.random_range(1..=6);
            face_counts[face - 1] += 1;
        }

        assert!(
            face_counts
                .into_iter()
                .all(|count| (9_000..=11_000).contains(&count))
        );
    }

    #[test]
    fn next_railroad_wraps_around_the_board() {
        assert_eq!(next_square(7, &[5, 15, 25, 35]), 15);
        assert_eq!(next_square(35, &[5, 15, 25, 35]), 5);
    }

    fn new_board() -> Board {
        let mut random = StdRng::seed_from_u64(42);
        Board::new(&mut random)
    }

    #[test]
    fn game_records_every_landing() {
        let mut game = Game::new(1234, 6);
        for _ in 0..10_000 {
            game.take_turn();
        }

        assert!(game.board.landings > 0);
        assert_eq!(
            game.board.landing_counts.iter().sum::<u64>(),
            game.board.landings
        );
        assert!(game.board.landing_counts[10] > 0);
    }

    #[test]
    fn simulation_results_pool_landing_counts_for_each_property_set() {
        let mut results = SimulationResults::default();
        let mut first_game = new_board();
        first_game.landing_counts[1] = 7;
        first_game.landing_counts[3] = 11;
        first_game.landing_counts[4] = 13;
        first_game.landings = 31;
        results.record_game(&first_game);

        let mut second_game = new_board();
        second_game.landing_counts[1] = 2;
        second_game.landing_counts[3] = 3;
        second_game.landings = 5;
        results.record_game(&second_game);

        assert_eq!(results.landings_for_set(PropertySet::Brown), 23);
        assert_eq!(results.landings_for_set(PropertySet::Green), 0);
        assert_eq!(results.landings, 36);
    }

    #[test]
    fn simulation_results_merge_worker_totals() {
        let mut total = SimulationResults::default();
        total.landing_counts[1] = 7;
        total.landings = 10;

        let mut worker = SimulationResults::default();
        worker.landing_counts[1] = 5;
        worker.landings = 6;

        total.merge(worker);

        assert_eq!(total.landing_counts[1], 12);
        assert_eq!(total.landings, 16);
    }

    #[test]
    fn simulation_results_pool_hotel_rent_generated_by_property_set() {
        let mut results = SimulationResults::default();
        let mut first_game = new_board();
        first_game.landing_counts[1] = 2;
        first_game.landing_counts[3] = 3;
        results.record_game(&first_game);

        let mut worker_results = SimulationResults::default();
        let mut second_game = new_board();
        second_game.landing_counts[1] = 4;
        second_game.landing_counts[3] = 1;
        worker_results.record_game(&second_game);
        results.merge(worker_results);

        let total_rent = results.rent_generated_for_set(PropertySet::Brown);
        assert_eq!(total_rent, 3300);
        assert_eq!(total_rent as f64 / 2.0, 1650.0);
        assert_eq!(results.median_property_rent(1), Some(750.0));
        assert_eq!(results.median_unupgraded_property_rent(1), Some(6.0));
        assert_eq!(results.median_unupgraded_property_rent(3), Some(8.0));
        assert_eq!(results.median_set_rent(0), Some(1650.0));
        assert_eq!(results.median_set_rent(4), Some(0.0));
        assert_eq!(results.rent_generated_for_set(PropertySet::Green), 0);
    }

    #[test]
    fn compact_amount_formats_large_values_for_output() {
        assert_eq!(compact_amount(999.0), "999");
        assert_eq!(compact_amount(1_234.0), "1.2K");
        assert_eq!(compact_amount(999_999.0), "1.0M");
        assert_eq!(compact_amount(1_234_567.0), "1.2M");
        assert_eq!(compact_amount(12.5), "12.5");
    }

    #[test]
    fn cost_to_rent_ratios_cover_single_rent_and_simulated_rent() {
        assert_eq!(cost_to_rent_ratio(620, 450.0), "1.38:1");
        assert_eq!(cost_to_rent_ratio(620, 162_800.0), "1:262.6");
        assert_eq!(cost_to_rent_ratio(620, 0.0), "N/A");
    }

    #[test]
    fn property_development_costs_include_houses_for_the_whole_set() {
        assert_eq!(property_hotel_development_cost(PropertySet::Brown, 50), 570);
        assert_eq!(complete_set_hotel_cost(PropertySet::Brown), 620);
        assert_eq!(
            property_hotel_development_cost(PropertySet::Green, 200),
            3520
        );
        assert_eq!(complete_set_hotel_cost(PropertySet::Green), 3920);
    }

    #[test]
    fn property_set_max_hotel_rent_uses_the_highest_property_rent() {
        assert_eq!(
            property_set_economics(PropertySet::Brown).max_hotel_rent,
            450
        );
        assert_eq!(
            property_set_economics(PropertySet::DarkBlue).max_hotel_rent,
            2000
        );
    }

    #[test]
    fn landing_on_go_to_jail_sends_player_to_jail() {
        let mut board = new_board();
        board.position = 20;

        assert_eq!(board.apply_roll(DiceRoll(5, 5), 1), RollOutcome::EndTurn);
        assert_eq!(board.position, 10);
        assert!(board.in_jail);
        assert_eq!(board.landing_counts[10], 1);
    }

    #[test]
    fn board_spaces_declare_card_and_jail_effects() {
        assert_eq!(BOARD[2].effect(), Some(SpaceEffect::DrawCommunityChest));
        assert_eq!(BOARD[7].effect(), Some(SpaceEffect::DrawChance));
        assert_eq!(BOARD[30].effect(), Some(SpaceEffect::GoToJail));
        assert_eq!(BOARD[4].effect(), None);
        assert_eq!(BOARD[1].effect(), None);
    }

    #[test]
    fn jail_requires_doubles_or_three_failed_attempts() {
        let mut board = new_board();
        board.position = 10;
        board.in_jail = true;

        for expected_attempt in 1..=2 {
            assert_eq!(board.apply_roll(DiceRoll(1, 2), 0), RollOutcome::EndTurn);
            assert!(board.in_jail);
            assert_eq!(board.jail_attempts, expected_attempt);
            assert_eq!(board.landings, 0);
        }

        assert_eq!(board.apply_roll(DiceRoll(1, 2), 0), RollOutcome::EndTurn);
        assert!(!board.in_jail);
        assert_eq!(board.position, 13);
        assert_eq!(board.landing_counts[13], 1);
    }

    #[test]
    fn doubles_release_player_from_jail_without_an_extra_roll() {
        let mut board = new_board();
        board.position = 10;
        board.in_jail = true;

        assert_eq!(board.apply_roll(DiceRoll(3, 3), 1), RollOutcome::EndTurn);
        assert!(!board.in_jail);
        assert_eq!(board.position, 16);
        assert_eq!(board.landing_counts[16], 1);
    }

    #[test]
    fn third_doubles_sends_player_to_jail_without_moving() {
        let mut board = new_board();

        assert_eq!(board.apply_roll(DiceRoll(4, 4), 3), RollOutcome::EndTurn);
        assert_eq!(board.position, 10);
        assert!(board.in_jail);
        assert_eq!(board.landing_counts[10], 1);
    }

    #[test]
    fn spaces_store_property_sets_and_use_gray_for_other_spaces() {
        let groups = [
            [1, 3, 0],
            [6, 8, 9],
            [11, 13, 14],
            [16, 18, 19],
            [21, 23, 24],
            [26, 27, 29],
            [31, 32, 34],
            [37, 39, 0],
        ];
        for group in groups {
            let first_space = BOARD[group[0]];
            let second_space = BOARD[group[1]];
            assert!(matches!(first_space, Space::Property { .. }));
            assert_eq!(first_space.terminal_color(), second_space.terminal_color());
            if group[2] != 0 {
                assert_eq!(
                    first_space.terminal_color(),
                    BOARD[group[2]].terminal_color()
                );
            }
        }
        for index in [
            0, 2, 4, 5, 7, 10, 12, 15, 17, 20, 22, 25, 28, 30, 33, 35, 36, 38,
        ] {
            assert!(!matches!(BOARD[index], Space::Property { .. }));
            assert_eq!(BOARD[index].terminal_color(), GRAY);
        }
    }
}
