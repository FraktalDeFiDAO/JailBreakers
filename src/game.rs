use serde::Serialize;

const PROPERTY_DATA: [(&str, i32, i32, &str); 12] = [
    ("Pier 9", 300, 36, "Harbor Row"),
    ("Ferry Depot", 340, 42, "Harbor Row"),
    ("Mercy Market", 220, 25, "Old Market"),
    ("Union Arcade", 260, 30, "Old Market"),
    ("Afterglow Club", 280, 32, "Neon Mile"),
    ("Velvet Room", 320, 38, "Neon Mile"),
    ("Palm Court", 240, 27, "Garden Heights"),
    ("Cypress Hotel", 290, 34, "Garden Heights"),
    ("Ironworks Garage", 200, 23, "Foundry"),
    ("Switchyard", 250, 29, "Foundry"),
    ("Marina Casino", 380, 45, "Sunset Strip"),
    ("Skyline Suites", 420, 50, "Sunset Strip"),
];

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Property {
    pub id: usize,
    pub name: String,
    pub price: i32,
    pub rent: i32,
    pub owner: Option<String>,
    pub level: u8,
    pub district: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Player {
    pub name: String,
    pub cash: i32,
    pub heat: u8,
    pub position: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Players {
    pub player: Player,
    pub rival: Player,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameState {
    pub turn: u32,
    pub properties: Vec<Property>,
    pub players: Players,
    pub jobs_used: bool,
    pub log: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionResult {
    pub ok: bool,
    pub message: String,
    pub roll: Option<u8>,
    pub landed: Option<usize>,
    pub rent: i32,
}

impl GameState {
    pub fn new() -> Self {
        let properties = PROPERTY_DATA
            .iter()
            .enumerate()
            .map(|(id, (name, price, rent, district))| Property {
                id,
                name: (*name).to_owned(),
                price: *price,
                rent: *rent,
                owner: None,
                level: 0,
                district: (*district).to_owned(),
            })
            .collect();
        Self {
            turn: 1,
            properties,
            players: Players {
                player: Player {
                    name: "You".to_owned(),
                    cash: 1_000,
                    heat: 0,
                    position: 0,
                },
                rival: Player {
                    name: "The Vipers".to_owned(),
                    cash: 1_000,
                    heat: 0,
                    position: 6,
                },
            },
            jobs_used: false,
            log: vec!["The city is open. Make your first move.".to_owned()],
        }
    }

    pub fn buy_property(&mut self, player_id: &str, property_id: usize) -> ActionResult {
        let Some(property) = self.properties.get(property_id) else {
            return ActionResult::error("Unknown property.");
        };
        let Some(player) = self.player(player_id) else {
            return ActionResult::error("Unknown player.");
        };
        if player.position != property_id {
            return ActionResult::error("Land on a property before buying it.");
        }
        if property.owner.is_some() {
            return ActionResult::error("This property already has an owner.");
        }
        let price = property.price;
        let name = property.name.clone();
        let player_name = {
            let Some(player) = self.player_mut(player_id) else {
                return ActionResult::error("Unknown player.");
            };
            if player.cash < price {
                return ActionResult::error("Not enough cash.");
            }
            player.cash -= price;
            player.name.clone()
        };
        self.properties[property_id].owner = Some(player_id.to_owned());
        self.log.insert(
            0,
            format!("{} bought {} for ${}.", player_name, name, price),
        );
        ActionResult::success(format!("{} is yours.", name))
    }

    pub fn upgrade_property(&mut self, player_id: &str, property_id: usize) -> ActionResult {
        let Some(property) = self.properties.get(property_id) else {
            return ActionResult::error("Unknown property.");
        };
        if property.owner.as_deref() != Some(player_id) {
            return ActionResult::error("You do not own this property.");
        }
        if !self.owns_district(player_id, property_id) {
            return ActionResult::error("Own the full district before upgrading.");
        }
        if property.level >= 2 {
            return ActionResult::error("This property is fully upgraded.");
        }
        let cost = (property.price as f64 * 0.45).round() as i32;
        let Some(player) = self.player_mut(player_id) else {
            return ActionResult::error("Unknown player.");
        };
        if player.cash < cost {
            return ActionResult::error("Not enough cash.");
        }
        player.cash -= cost;
        self.properties[property_id].level += 1;
        let name = self.properties[property_id].name.clone();
        let level = self.properties[property_id].level;
        self.log.insert(
            0,
            format!("{} upgraded to level {} for ${}.", name, level, cost),
        );
        ActionResult::success(format!("{} upgraded.", name))
    }

    pub fn resolve_landing(&mut self, player_id: &str, property_id: usize) -> ActionResult {
        let Some(property) = self.properties.get(property_id) else {
            return ActionResult::error("Unknown property.");
        };
        let Some(owner_id) = property.owner.clone() else {
            return ActionResult::success("Unclaimed property.");
        };
        if owner_id == player_id {
            return ActionResult::success("Your own property.");
        }
        let rent = self.rent_for(property_id);
        let paid = {
            let Some(player) = self.player_mut(player_id) else {
                return ActionResult::error("Unknown player.");
            };
            let paid = rent.min(player.cash);
            player.cash -= paid;
            paid
        };
        if let Some(owner) = self.player_mut(&owner_id) {
            owner.cash += paid;
        }
        let name = self.properties[property_id].name.clone();
        let payer = self
            .player(player_id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| player_id.to_owned());
        self.log
            .insert(0, format!("{} paid ${} rent at {}.", payer, paid, name));
        ActionResult {
            ok: true,
            message: format!("Rent paid: ${}.", paid),
            roll: None,
            landed: Some(property_id),
            rent: paid,
        }
    }

    pub fn roll_player(&mut self, roll: u8) -> ActionResult {
        if !(1..=6).contains(&roll) {
            return ActionResult::error("Roll must be between 1 and 6.");
        }
        let previous = self.players.player.position;
        let next = (previous + usize::from(roll)) % self.properties.len();
        if next < previous {
            self.players.player.cash += 100;
            self.log.insert(
                0,
                "You looped back through the city gates: +$100.".to_owned(),
            );
        }
        self.players.player.position = next;
        let mut result = self.resolve_landing("player", next);
        let property_name = self.properties[next].name.clone();
        if result.rent == 0 {
            result.message = format!("Landed on {}.", property_name);
        }
        result.roll = Some(roll);
        result.landed = Some(next);
        result
    }

    pub fn run_job(&mut self, player_id: &str, job_index: usize) -> ActionResult {
        if player_id != "player" {
            return ActionResult::error("Only the player can run jobs.");
        }
        if self.jobs_used {
            return ActionResult::error("You already ran a job this round.");
        }
        let jobs = [
            ("Boost a delivery van", 150, 1),
            ("Lift a rival’s ledger", 220, 2),
            ("Rig the district auction", 300, 3),
        ];
        let Some((name, payout, heat)) = jobs.get(job_index).copied() else {
            return ActionResult::error("Unknown job.");
        };
        self.players.player.cash += payout;
        self.players.player.heat += heat;
        self.jobs_used = true;
        self.log.insert(
            0,
            format!("You ran ‘{}’: +${}, +{} heat.", name, payout, heat),
        );
        ActionResult::success(format!("Job complete: +${}, +{} heat.", payout, heat))
    }

    pub fn end_turn(&mut self, roll: u8) -> ActionResult {
        if !(1..=6).contains(&roll) {
            return ActionResult::error("Roll must be between 1 and 6.");
        }
        let previous = self.players.rival.position;
        let next = (previous + usize::from(roll)) % self.properties.len();
        if next < previous {
            self.players.rival.cash += 100;
            self.log.insert(
                0,
                "The Vipers passed the city gates and collected $100.".to_owned(),
            );
        }
        self.players.rival.position = next;
        let landed = self.properties[next].clone();
        let mut result = if landed.owner.as_deref() == Some("player") {
            self.resolve_landing("rival", next)
        } else if landed.owner.is_none() && self.players.rival.cash >= landed.price {
            self.buy_property("rival", next)
        } else {
            ActionResult::success(format!("The Vipers landed on {}.", landed.name))
        };
        result.roll = Some(roll);
        result.landed = Some(next);
        self.apply_sweep("rival");
        self.apply_sweep("player");
        self.turn += 1;
        self.jobs_used = false;
        result
    }

    fn apply_sweep(&mut self, player_id: &str) {
        let Some(player) = self.player_mut(player_id) else {
            return;
        };
        if player.heat >= 3 {
            player.cash = (player.cash - 50).max(0);
            player.heat -= 2;
            let name = player.name.clone();
            self.log.insert(
                0,
                format!("A police sweep hit {}: $50 fine, heat reduced.", name),
            );
        }
    }

    fn rent_for(&self, property_id: usize) -> i32 {
        let property = &self.properties[property_id];
        let Some(owner_id) = property.owner.as_deref() else {
            return 0;
        };
        let owns_set = self
            .properties
            .iter()
            .filter(|item| item.district == property.district)
            .all(|item| item.owner.as_deref() == Some(owner_id));
        let set_multiplier = if owns_set { 1.5 } else { 1.0 };
        let level_multiplier = 1.0 + f64::from(property.level) * 0.75;
        (f64::from(property.rent) * set_multiplier * level_multiplier).round() as i32
    }

    fn owns_district(&self, player_id: &str, property_id: usize) -> bool {
        let Some(property) = self.properties.get(property_id) else {
            return false;
        };
        self.properties
            .iter()
            .filter(|item| item.district == property.district)
            .all(|item| item.owner.as_deref() == Some(player_id))
    }

    fn player(&self, player_id: &str) -> Option<&Player> {
        match player_id {
            "player" => Some(&self.players.player),
            "rival" => Some(&self.players.rival),
            _ => None,
        }
    }

    fn player_mut(&mut self, player_id: &str) -> Option<&mut Player> {
        match player_id {
            "player" => Some(&mut self.players.player),
            "rival" => Some(&mut self.players.rival),
            _ => None,
        }
    }
}

impl ActionResult {
    fn success(message: impl Into<String>) -> Self {
        Self {
            ok: true,
            message: message.into(),
            ..Self::default()
        }
    }

    fn error(message: impl Into<String>) -> Self {
        Self {
            ok: false,
            message: message.into(),
            ..Self::default()
        }
    }
}
