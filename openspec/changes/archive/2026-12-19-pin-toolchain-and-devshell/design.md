# Design — pin-toolchain-and-devshell

## Decisions

| # | Decision | Options rejected | Falsifier |
| --- | --- | --- | --- |
| D1 | The dev Python environment is a package (`packages.sporvaerk-dev-python`) referenced by the devshell and by `checks.dev-python-imports`. | A `mkShell`-local `withPackages` (a second environment the checks cannot see, versions drift); `python3Packages` from the registry (`nixpkgs#…` resolves outside the lock). | If `config.packages.sporvaerk-dev-python` is not visible to the devshell module at evaluation. |
| D2 | Pins are asserted as literals in `checks.pins`, not generated. A bump is a deliberate edit of the literal in the same commit as `nix flake update`. | A generated report with no comparison (records but never fails); no pin check (drift is silent). | The literal and the resolved version disagree — the check fails naming the tool and both values. Self-tested inside the check with a deliberately wrong value. |
| D3 | The check self-tests: it calls its own comparer with a wrong value and requires a non-zero result, so "the check can fail" is proven in every run. | Rely on a future planted violation. | If the comparer returns 0 on mismatch the check fails on its own self-test. |

## Measurements

- Dev env: python 3.13.16 with ezdxf 1.4.4, shapely 2.1.2, svgpathtools 1.8.0, trimesh 5.1.1,
  numpy 2.5.3, pillow 12.3.0, pytest 9.1.1.
- openscad from the pin: `2021.01-unstable-2026-07-20` (`openscad-unstable`).
