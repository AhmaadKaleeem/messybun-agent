# Reused source

| Source | Revision | Source files | License | Adoption |
| --- | --- | --- | --- | --- |
| Happier | `925f6a1937210baf971b51d886704dd26099d0f9` | `apps/cli/src/backends/codex/appServer/client/createCodexAppServerClient.ts`, `apps/cli/src/backends/codex/appServer/runtime.ts`, `apps/cli/src/backends/codex/utils/permissionModePolicy.ts` | [MIT](licenses/happier-MIT.txt) | Adapted native initialization, thread and turn requests, streamed delta handling, and read-only policy into a single-turn Rust stdio adapter. |
| Messy Bun prototype | `7e379c58` | `apps/cli/src/session/workflows/happierCapabilities.ts` | [MIT](licenses/happier-MIT.txt) | Reused the account-read request and auth classification. The Rust probe leaves quota reads for the account integration. |

Agent Router, Agent Client Protocol, Cezar and the other reference repositories remain candidates. No source from those repositories is included in this checkpoint.

The Rust and npm lockfiles pin the external dependencies. The initial Windows dependency inventory found MIT, Apache-2.0, Unicode-3.0, MPL-2.0, BSD, and other license expressions in Cargo metadata. Before installer distribution, generate and review the license and notice bundle against the packaged dependency set. The supplied Messy Bun logo is a product asset and is not taken from a reference repository.

## Rust dependencies added by module
| Crate | License | Module | Why |
| --- | --- | --- | --- |
| `process-wrap` 11 | Apache-2.0 OR MIT | M01 | Windows Job Object and Unix process group around Tokio processes. Used as a dependency, nothing copied. |
| `rusqlite` 0.37 with bundled SQLite | MIT (SQLite is public domain) | M31 | Local history database. Dependency. |
| `which` 8 | MIT | M32 | Finds installed command line tools. Dependency. |

`src/discovery.rs` follows the install folder list in `cezar` `packages/cezar/src/core/claude-bin.ts` (MIT). Rewritten in Rust, no text copied.

## Engineering skills

- From Fixious's local `.agents/skills/`, copied `code-review-and-quality`, `code-simplification`, `debugging-and-error-recovery`, and `test-driven-development` with their companion references. Fixious pins [Addy Osmani's Agent Skills](https://github.com/addyosmani/agent-skills/tree/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74) at `e997ac5b9a74eab332d5e9793bb38a38c8cfdd74`. [MIT notice](.agents/skills/LICENSE-addyosmani.txt).
- From Fixious `318b018`, copied `codebase-design` and `secure-oauth-oidc`. Restored their companion references from [Paul Hammond's dotfiles](https://github.com/citypaul/.dotfiles/tree/67d1b74409be1023016e2e6bc8731a33ce0ed4a9/claude/.claude/skills) after matching both Fixious skill files to upstream Git blobs. The [upstream notice](.agents/skills/LICENSE-citypaul-dotfiles.txt) and [Codebase Design license](.agents/skills/codebase-design/LICENSE) are included.
- [Repository engineering rules](AGENTS.md) adapt Fixious's `AGENTS.md`, `docs/engineering/principles.md`, and `docs/engineering/testing-verification.md` to Rust, Tauri, and native agent providers.

## IBM Plex Sans

- Source: `@fontsource/ibm-plex-sans` package, latin subset, weights 400, 500, 600.
- License: SIL OFL 1.1, [copy](licenses/ibm-plex-sans-OFL.txt).
- Destination: `desktop/public/fonts/`. Unmodified.

## Messy Bun logo

`desktop/public/logo.png`, `mark.png` and `desktop/src-tauri/icons/icon.ico` are derived from the owner's supplied logo: background removed, `mark.png` and the icon cropped to the knot (2026-12-14).

## Codex model list

`model/list` response fields follow Happier's `appServer/sessionControlsMetadata.ts` (same revision and license as above); the Rust code is new.

## Claude account query

The use of the CLI control requests `list_models` and `get_usage` follows `cezar` `claude-model-catalog.ts` (MIT) and `emdash` `impl/claude/usage.ts` (Apache-2.0) as a pattern only. The Rust code is new and was written against replies recorded on this computer.
