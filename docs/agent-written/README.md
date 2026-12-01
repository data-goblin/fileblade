This file was written by an agent.

# Agent-written documentation

Technical documentation maintained by coding agents. The project `README.md`
is maintained separately.

## Documents

- [Feature documentation](../../features/index.md): observable workflows,
  logically grouped by workspace, pane, operation, integration and delivery,
  with screenshot and short video coverage tracked for each feature
- [Release notes](../../features/release/release-notes.md): illustrated native release summary, installation, download verification and earlier release history.
- [v0.2.0 readiness](../../features/release/readiness.md): reviewed fixes, local validation and remaining release gates.
- [Release classification decisions](../../features/release/decisions.md): Jev context and probability distributions.
- [Feature evidence standard](../../features/evidence.md): capture geometry, SVG branding, visual review, and provenance
- [Extension-system design](design.md): native discovery, provider ownership,
  shared services and trust boundaries
- [Architecture](../../ARCHITECTURE.md): how the whole application is split up
  and how data moves through it
- [Keybindings](keybindings.md): user configuration for pane navigation,
  folding, search and help
- [Git status](git-status.md): status markers and repository summary preferences
- [Extensions](../../EXTENSIONS.md): the public contract for blade modules and
  other FileBlade extension points, including image galleries, file-menu actions
  and showing a module's own item in Properties
- [Security](../../SECURITY.md): trust boundaries, filesystem protections,
  command execution, previews, IPC, and known limits
- [Build provenance](build-provenance.md): manual GitHub delivery builds,
  exact-commit artifact attestations and independent verification
- [Contributing](../../CONTRIBUTING.md): repository layout and development
  workflow
- [Third-party notices](../../THIRD_PARTY_NOTICES.html): generated dependency
  licenses and source links accompanying the bundled backend
- [UI expectations](../../tests/EXPECTATIONS.md): behavior checked in the
  headless desktop test
- [Agent guidelines](../../AGENTS.md): rules coding agents must follow in
  this repository

## Filename convention

Lowercase `design.md` means **technical product design**: behavior, ownership,
boundaries, decisions, and tradeoffs.

Uppercase `DESIGN.md` is reserved for a **visual design system** if FileBlade
ever needs one: colors, typography, spacing, components, and writing style.
FileBlade does not currently have that separate document.
