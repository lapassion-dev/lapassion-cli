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

  Games & Dynamic Game Schemes:
  3. Create & list games (each game embeds its Audio Studio):
       lapassion game create "My Game"
       lapassion game list
       lapassion game show my-game
  4. Inspect dynamic Game Scheme JSON schema & sync a game's structure (characters, mechanics, objects, params, relations):
       lapassion game scheme schema
       lapassion game scheme example
       lapassion game scheme validate scheme.json
       lapassion game scheme sync my-game scheme.json
       lapassion game scheme show my-game

  Embedded Game Audio Studio (also available via legacy 'lapassion audio ...' alias):
  5. Inspect Audio Studio JSON schema & sync audio manifest (chapters + NPCs + scripts + heard cues + SFX):
       lapassion game audio schema show
       lapassion game audio schema example
       lapassion game audio validate audio.json --kind game
       lapassion game audio sync audio.json
  6. Manage & calibrate sound effects (Stable Audio 3 / MMAudio):
       lapassion game audio sfx list --game my-game
       lapassion game audio sfx upsert --game my-game --key glass_shatter --name "Glass Shatter" \
         --category destruction --duration 3.0 --volume-db -12.0 --prompt "Large glass window shattering"
       lapassion game audio sfx set-volume --game my-game --sound glass_shatter --volume-db -14.0
       lapassion game audio sfx generate --game my-game --sound glass_shatter
  7. Manage NPC portraits, speaker voice refs, and voice generation:
       lapassion game audio npc portrait --game my-game --chapter ch1 --npc mara_voss portrait.png
       lapassion game audio npc voice-ref --game my-game --chapter ch1 --npc mara_voss ref.wav
       lapassion game audio npc generate --game my-game --chapter ch1 --npc mara_voss --only-missing
       lapassion game audio generate my-game --scope all --only-missing
  8. Export complete voice-map.json + transcoded voice & SFX audio clips:
       lapassion game audio export --game my-game --format ogg --out ./audio

  Shell completions & Uninstall:
       lapassion completions zsh --install
       lapassion uninstall [--yes] [--keep-config]

Resolution order:
  Server:  --server URL  >  LAPASSION_POOL_URL / POOL_URL (env/.env)  >  saved server  >  https://lapassion.dev
  Auth:    --api-key KEY >  LAPASSION_API_KEY (env/.env)               >  saved API key >  saved login session
