{ root, pkgs, ... }:
{
  pre-commit = {
    # `pre-commit run --all-files` runs inside `nix flake check`; a fixer hook there reports
    # modified files on a read-only store copy, so keep the tree formatted in the checkout.
    check.enable = true;

    settings = {
      # `root`, not `self`: git-hooks sets `fileset.toSource { root = src; … }`, and a store
      # path is string-like, which `toSource` refuses.
      src = root;

      # The classic runner: the module switches to `prek` when that package is pinned, and
      # prek's shims expect `prek install` while the installer still runs `pre-commit install`.
      package = pkgs.pre-commit;

      excludes = [ "flake.lock" ];

      hooks = {
        treefmt.enable = true;

        statix.enable = true;
        deadnix.enable = true;

        # The hook is `mixed-line-endings`; its binary is `mixed-line-ending`. A wrong name
        # fails as "accessed but has no value defined" rather than as a typo.
        mixed-line-endings = {
          enable = true;
          args = [ "--fix=lf" ];
        };
        # A unified diff legitimately contains lines that are a single space (empty context);
        # trimming them would make the patch wrong, so patches/ is exempt from this hook.
        trim-trailing-whitespace = {
          enable = true;
          excludes = [ "^patches/" ];
        };
        end-of-file-fixer.enable = true;
        check-merge-conflicts.enable = true;
        check-case-conflicts.enable = true;
        detect-private-keys.enable = true;
        check-added-large-files = {
          enable = true;
          args = [ "--maxkb=512" ];
        };
      };
    };
  };
}
