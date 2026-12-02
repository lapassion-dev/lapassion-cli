Workflow:
  1. Log in (create an account on the website first):
       lapassion login
  2. Inside your project folder, register the project:
       lapassion project create [NAME]
  3. Upload and queue indexing:
       lapassion index [--reprepare]
  4. Cancel a queued or running index:
       lapassion project cancel
  5. Delete a project:
       lapassion project delete

Pool URL resolution:
  --server URL  >  LAPASSION_POOL_URL / POOL_URL (env or .env)  >  saved login URL  >  https://lapassion.dev
