AUTHENTICATION
  lapassion auth --server https://lapassion.dev --key lp_...
  lapassion login --server https://lapassion.dev
  lapassion whoami
  lapassion logout

AUDIO STUDIO AGENT WORKFLOW
  1. Inspect schema & canonical multi-chapter example:
       lapassion schema show
       lapassion schema example > game-audio.json
  2. Validate before syncing:
       lapassion validate game-audio.json --kind game
  3. Sync entire game (chapters + NPCs + global & chapter SFX):
       lapassion game sync game-audio.json
  4. Upload portraits / speaker voice refs or manage individual SFX:
       lapassion npc portrait --game my-game --chapter ch1 --npc guard guard.png
       lapassion npc voice-ref --game my-game --chapter ch1 --npc guard ref.wav
       lapassion sfx upsert --game my-game --name "Glass Shatter" --category destruction --prompt "Heavy glass pane shattering"
       lapassion sfx set-volume --game my-game --sound glass_shatter --volume-db -3.5
  5. Synthesize voices & SFX on connected GPU audio miners:
       lapassion game generate my-game --scope all --only-missing
       lapassion npc generate --game my-game --chapter ch1 --npc guard --only-missing
       lapassion sfx generate --game my-game --sound glass_shatter
  6. Export transcoded audio bundle + voice-map.json:
       lapassion export --game my-game --format ogg --sample-rate 44100 --channels mono -o ./audio

SERVER & AUTH RESOLUTION
  Server: --server URL -> LAPASSION_POOL_URL / POOL_URL -> saved server -> default
  Auth:   --api-key KEY -> LAPASSION_API_KEY -> saved API key -> saved CLI session
