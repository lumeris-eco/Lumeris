<p align="center"><img src="assets/avatar.png" alt="Lumeris" width="160"></p>

# Lumeris

Lumeris lets you host your own **Emil Chronicle Online** world (a private server). It is only the server:
players still need the game client to play. There is no public server to join from this page.

On a Lumeris server, players create characters, explore the maps, fight monsters, learn skills, talk to
NPCs and take on quests.

## What works today

- Accounts, character creation and the server list
- The game world: maps, monsters, items and NPC shops
- Combat with more than 1,100 skills, buffs and status effects
- Monsters and partners that fight on their own
- NPCs, quests and events (new, still being tested)
- Characters are saved automatically

## Status

Lumeris is still in development. It can be played with the game client, but some features are missing
and you may run into bugs. Things change often.

## Run your own server

You need [Docker](https://docs.docker.com/get-docker/) and a folder with the game's data files (item,
monster and map tables). The game client and the game data are not included here: use your own copy.

1. Copy `.env.example` to `.env` and open it. Set:
   - the folder with your game data (it needs a `Config` folder inside, which may be empty),
   - the address players will connect to,
   - your own passwords in place of the two `change-me` values. Choose them before the first start:
     changing them later needs a fresh database.
2. Start the server:

   ```sh
   docker compose up -d --build
   ```

3. Create an account for each player. After running the command, type the account's password and press
   Enter (no prompt appears, and the password is visible while you type):

   ```sh
   docker compose exec login lumeris-login create-account <name>
   ```

Players then set the address from `.env` in their game client and log in with their account. Ports 12000,
12001 and 12002 must be reachable from their computers.

## For developers

Lumeris is written in Rust and stores its data in PostgreSQL. Build it with `cargo build --release` and
run the tests with `cargo test --workspace`. The server settings used by Docker are in `docker/config/`.
