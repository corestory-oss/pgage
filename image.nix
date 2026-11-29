{
  bashInteractive,
  buildEnv,
  coreutils,
  dockerTools,
  findutils,
  postgresql,
  writeShellScript,
}:
let
  pg = postgresql.withPackages (ps: [ ps.age ]);

  entrypoint = writeShellScript "pgage-entrypoint" ''
    set -euo pipefail
    if [ ! -s "$PGDATA/PG_VERSION" ]; then
      ${pg}/bin/initdb --username=postgres --auth=trust -D "$PGDATA"
      echo "listen_addresses = '*'" >> "$PGDATA/postgresql.conf"
      echo "host all all all trust" >> "$PGDATA/pg_hba.conf"
    fi
    exec ${pg}/bin/postgres "$@"
  '';
in
dockerTools.buildImage {
  name = "pgage";
  tag = pg.version;
  created = "now";

  copyToRoot = buildEnv {
    name = "image-root";
    paths = [
      (dockerTools.fakeNss.override {
        extraPasswdLines = [
          "postgres:x:1000:1000:postgres:/var/empty:/bin/sh"
        ];
        extraGroupLines = [
          "postgres:x:1000:"
        ];
      })
      bashInteractive
      coreutils
      findutils
      pg
    ];
  };

  runAsRoot = ''
    #!${bashInteractive}/bin/bash
    mkdir -p /data /run/postgresql
    chown postgres:postgres /data /run/postgresql
  '';
  config = {
    Entrypoint = [ entrypoint ];
    Cmd = [ ];
    Env = [ "PGDATA=/data" ];
    User = "postgres";
    Group = "postgres";
  };
}
