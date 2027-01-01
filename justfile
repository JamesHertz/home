run-server: local-deploy
    cargo watch -c -x run

local-deploy:
    docker compose up -d
