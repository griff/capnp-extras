check-all:
    nom build --file . check-all
ci:
    nix build --file . check-all --log-format bar-with-logs
update-pins:
    npins update
update: update-pins
