{
  inputs = {
    nixpkgs.url = "nixpkgs/nixos-26.05";
    fenix = {
      url = "fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    flake-utils.url = "flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      fenix,
      flake-utils,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        pkgs = nixpkgs.legacyPackages.${system};

        checkComponents = [
          "cargo"
          "clippy"
          "rustc"
          "rustfmt"
        ];

        buildToolchain = fenix.packages.${system}.stable.withComponents checkComponents;
        devToolchain = fenix.packages.${system}.stable.withComponents (
          checkComponents
          ++ [
            "rust-analyzer"
            "rust-src"
          ]
        );

        platform = pkgs.makeRustPlatform {
          cargo = buildToolchain;
          rustc = buildToolchain;
        };

        cargoToml = pkgs.lib.importTOML ./Cargo.toml;
        rustEnv = {
          # Use the wrapped linker on Linux so native libraries get an RPATH.
          RUSTFLAGS =
            pkgs.lib.optionalString pkgs.stdenv.isLinux "-Clink-self-contained=-linker "
            + "--remap-path-prefix=${buildToolchain}=/rustc";
          OPENSSL_NO_VENDOR = "1";
        };
      in
      {
        packages.default = platform.buildRustPackage (
          rustEnv
          // rec {
            pname = cargoToml.package.name;
            version = cargoToml.package.version;
            description = cargoToml.package.description;
            nativeBuildInputs = [ pkgs.llvmPackages.bintools ];
            nativeCheckInputs = [ pkgs.nixfmt ];
            checkPhase = ''
              runHook preCheck
              ./check.sh
              runHook postCheck
            '';

            src = pkgs.lib.cleanSource ./.;

            cargoLock = {
              lockFile = ./Cargo.lock;
            };
          }
        );

        devShells.default = pkgs.mkShell (
          rustEnv
          // {
            inputsFrom = [ self.packages.${system}.default ];
            nativeBuildInputs = [
              devToolchain
              pkgs.nixfmt
            ];
            RUST_LOG = "debug";
          }
        );
      }
    );
}
