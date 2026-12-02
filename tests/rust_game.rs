use city_of_fortune::game::GameState;

#[test]
fn game_starts_with_two_crews_and_twelve_properties() {
    let game = GameState::new();
    assert_eq!(game.players.player.cash, 1_000);
    assert_eq!(game.players.rival.cash, 1_000);
    assert_eq!(game.properties.len(), 12);
}

#[test]
fn player_cannot_buy_a_property_without_landing_on_it() {
    let mut game = GameState::new();
    let result = game.buy_property("player", 1);
    assert!(!result.ok);
    assert!(game.properties[1].owner.is_none());
    assert_eq!(game.players.player.cash, 1_000);
}

#[test]
fn player_can_buy_a_property_after_landing_on_it() {
    let mut game = GameState::new();
    let result = game.buy_property("player", 0);
    assert!(result.ok);
    assert_eq!(game.properties[0].owner.as_deref(), Some("player"));
    assert_eq!(game.players.player.cash, 700);
}

#[test]
fn completed_district_increases_rent_and_transfers_money() {
    let mut game = GameState::new();
    game.properties[0].owner = Some("rival".into());
    game.properties[1].owner = Some("rival".into());
    let result = game.resolve_landing("player", 0);
    assert_eq!(result.rent, 54);
    assert_eq!(game.players.player.cash, 946);
    assert_eq!(game.players.rival.cash, 1_054);
}

#[test]
fn underworld_job_pays_cash_and_adds_heat() {
    let mut game = GameState::new();
    let result = game.run_job("player", 0);
    assert!(result.ok);
    assert_eq!(game.players.player.cash, 1_150);
    assert_eq!(game.players.player.heat, 1);
}

#[test]
fn tutorial_roll_lands_on_the_known_training_property() {
    let mut game = GameState::new();
    let result = game.roll_player(1);
    assert_eq!(result.landed, Some(1));
    assert_eq!(game.properties[1].name, "Ferry Depot");
}

#[test]
fn rival_turn_collects_rent_and_resets_round_state() {
    let mut game = GameState::new();
    game.properties[2].owner = Some("player".into());
    game.players.rival.position = 1;
    game.jobs_used = true;
    let result = game.end_turn(1);
    assert_eq!(result.rent, 25);
    assert_eq!(game.players.player.cash, 1_025);
    assert_eq!(game.turn, 2);
    assert!(!game.jobs_used);
}

#[test]
fn police_sweep_fines_player_at_three_heat() {
    let mut game = GameState::new();
    game.players.player.heat = 3;
    game.end_turn(1);
    assert_eq!(game.players.player.cash, 950);
    assert_eq!(game.players.player.heat, 1);
}
