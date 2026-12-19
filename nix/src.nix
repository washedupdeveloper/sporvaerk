{ pkgs, root, ... }:
# The Python packages in `src/` (outline2foam, layout), copied once for the launchers and
# checks. Only `src/` ships in the runtime closure (not the tests, docs or flake files).
{
  packages.toolgrid-py-src = pkgs.runCommandLocal "toolgrid-py-src" { } ''
    mkdir -p $out
    cp -r ${root}/src/. $out/
    chmod -R u+w $out
  '';
}
