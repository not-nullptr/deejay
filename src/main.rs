use banana::{player::Player, session::Session};

fn main() -> dbus::Result<()> {
    let session = Session::new()?;
    let players = Player::discover(session)?;

    for player in players {
        player.play()?;
    }

    Ok(())
}
