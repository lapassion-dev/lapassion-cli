Workflow:
  1. Authenticate (API key from Settings, or username/password login):
       lapassion auth --server http://127.0.0.1:8080 --key lp_...
       lapassion login
       lapassion whoami

  Code Refactor & Indexing Projects:
  2. Inside your project folder, register & index:
       lapassion project create [NAME]
       lapassion project index
       lapassion project cancel

  Game Audio Studio (Voices + SFX + Export):
  3. Inspect JSON schema & validate game/character manifests:
       lapassion audio schema show
       lapassion audio schema example
       lapassion audio validate game.json --kind game
  4. Sync an entire game (chapters + NPCs + scripts + heard cues + global/chapter SFX):
       lapassion audio game sync game.json
       lapassion audio game list
  5. Manage & calibrate sound effects (Stable Audio 3 / MMAudio):
       lapassion audio sfx list --game my-game
       lapassion audio sfx upsert --game my-game --key glass_shatter --name "Glass Shatter" \
         --category destruction --duration 3.0 --volume-db -12.0 --prompt "Large glass window shattering"
       lapassion audio sfx set-volume --game my-game --sound glass_shatter --volume-db -14.0
       lapassion audio sfx generate --game my-game --sound glass_shatter
  6. Manage NPC portraits, speaker voice refs, and voice generation:
       lapassion audio npc portrait --game my-game --chapter ch1 --npc mara_voss portrait.png
       lapassion audio npc voice-ref --game my-game --chapter ch1 --npc mara_voss ref.wav
       lapassion audio npc generate --game my-game --chapter ch1 --npc mara_voss --only-missing
       lapassion audio game generate my-game --scope all --only-missing
  7. Export complete voice-map.json + transcoded voice & SFX audio clips:
       lapassion audio export --game my-game --format ogg --out ./audio

  Shell completions & Uninstall:
       lapassion completions zsh --install
       lapassion uninstall [--yes] [--keep-config]

Resolution order:
  Server:  --server URL  >  LAPASSION_POOL_URL / POOL_URL (env/.env)  >  saved server  >  https://lapassion.dev
  Auth:    --api-key KEY >  LAPASSION_API_KEY (env/.env)               >  saved API key >  saved login session
