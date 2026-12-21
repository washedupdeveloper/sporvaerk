{
  description = "sporvaerk — tool storage for a real tool collection";

  inputs = {
    # The nixpkgs-unstable channel archive: the same pin the phoenix workstation uses,
    # so a package version measured there is the version built here.
    nixpkgs.url = "https://nixos.org/channels/nixpkgs-unstable/nixexprs.tar.xz";

    flake-parts = {
      url = "github:hercules-ci/flake-parts";
      inputs.nixpkgs-lib.follows = "nixpkgs";
    };

    # Hygiene hooks. Its nixpkgs follows this one so the hooks run against the same
    # package set as everything else.
    git-hooks = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    treefmt-nix = {
      url = "github:numtide/treefmt-nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    inputs@{
      self,
      flake-parts,
      ...
    }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      # One system, because one platform is targeted. A system this flake cannot build is a
      # promise it breaks; add others only with a gate that proves them.
      systems = [ "x86_64-linux" ];

      imports = [
        inputs.treefmt-nix.flakeModule
        inputs.git-hooks.flakeModule
      ];

      # The NixOS module phoenix imports as `inputs.sporvaerk.nixosModules.tracefinity` (M7b).
      # The launcher comes from this flake's packages for the evaluating system, so the module
      # resolves no pin of its own.
      flake.nixosModules.tracefinity =
        { pkgs, ... }:
        {
          imports = [
            (import ./nix/tracefinity-module.nix {
              launcher = self.packages.${pkgs.stdenv.hostPlatform.system}.tracefinity;
            })
          ];
        };

      perSystem = {
        # `./.` is lexical HERE, and a `_module.args` value keeps its type. A path passed
        # through an `import` argument is coerced to a store path, which is string-like.
        _module.args.root = ./.;

        imports = [
          ./nix/openspec.nix
          ./nix/treefmt.nix
          ./nix/hooks.nix
          ./nix/devshell.nix
          ./nix/devtools.nix
          ./nix/src.nix
          ./nix/tracefinity.nix
          ./nix/outline2foam.nix
          ./nix/layout.nix
          ./nix/solidcraft.nix
          ./nix/llm.nix
          ./nix/meshcheck.nix
          ./nix/outline2tray.nix
          ./nix/tray2foam.nix
          ./nix/checks.nix
        ];
      };
    };
}
