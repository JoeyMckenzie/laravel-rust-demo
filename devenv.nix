{ pkgs, ... }:

{
  packages = [
    pkgs.git
    pkgs.sqlite
  ];

  languages.rust = {
    enable = true;
    channel = "stable";
    version = "1.99.0";
  };

  dotenv.disableHint = true;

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

  processes = {
    serve.exec = "cargo run -- serve";
    queue.exec = "cargo run -- queue:work";
    schedule.exec = "cargo run -- schedule:work";
  };

  enterTest = ''
    cargo test
  '';
}
