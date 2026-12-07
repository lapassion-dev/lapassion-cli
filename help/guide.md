Workflow:
  1. Log in (create an account on the website first):
       lapassion login
  2. Inside your project folder, register the project:
       lapassion project create [NAME]
  3. Upload and queue indexing:
       lapassion project index
  4. Cancel a queued or running index:
       lapassion project cancel

Pool URL resolution:
  --server URL  >  LAPASSION_POOL_URL / POOL_URL (env or .env)  >  saved login URL  >  https://lapassion.dev
