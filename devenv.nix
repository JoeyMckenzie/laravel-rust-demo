{ pkgs, ... }:

{
  # sqlite is only here for poking at database/database.sqlite by hand;
  # the app links its own bundled copy.
  packages = [
    pkgs.git
    pkgs.sqlite
  ];

  # laravel-rust declares rust-version = "1.99", so pin exactly that.
  languages.rust = {
    enable = true;
    channel = "stable";
    version = "1.99.0";
  };

  # The app reads .env itself; devenv doesn't need to load it.
  dotenv.disableHint = true;

  # Runs once before the processes start: build, make sure there is a .env
  # with an app key, and bring the schema up to date.
  tasks."app:setup" = {
    exec = ''
      set -euo pipefail
      mkdir -p database
      [ -f .env ] || cp .env.example .env
      cargo build
      grep -q '^APP_KEY=.\+' .env || cargo run -- key:generate
      cargo run -- migrate
    '';
    before = [
      "devenv:processes:serve"
      "devenv:processes:queue"
      "devenv:processes:schedule"
    ];
  };

  # `devenv up` starts all three.
  processes = {
    # http://127.0.0.1:8000
    serve.exec = "cargo run -- serve";
    # Jobs, queued listeners, mail and workflow steps (QUEUE_CONNECTION=database).
    queue.exec = "cargo run -- queue:work";
    # Fires links:prune daily at 03:00 UTC.
    schedule.exec = "cargo run -- schedule:work";
  };

  enterTest = ''
    cargo test
  '';
}
