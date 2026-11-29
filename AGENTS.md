# AGENTS.md

## Third-party software trust and supply-chain security

Security and trustworthiness take priority over convenience when selecting anything for this project.

### Mandatory rules

1. **Prefer established, verifiable upstream projects.**
   - Prefer official repositories maintained by the original authors, recognized organizations, or clearly identified maintainers.
   - Verify the repository's identity, ownership, source URL, maintenance activity, release history, issue handling, and whether it is archived.
   - Check GitHub stars, forks, and community adoption as supporting signals. Popularity is not proof of safety and must never be the only reason to trust a project.
   - Prefer mature projects with transparent source code, reproducible or documented releases, and a meaningful security policy.

2. **Verify provenance before adding or running software.**
   - Use official project websites, official GitHub repositories, and trusted package registries.
   - Check release assets, checksums, signatures, publisher identity, and provenance attestations when available.
   - Do not download or execute binaries from random mirrors, file-sharing sites, unknown forks, comments, or unverified links.
   - Never treat a successful antivirus result or a high reputation score as a guarantee that software is safe.

3. **Audit dependencies before introducing them.**
   - Inspect direct and transitive dependencies, their maintainers, sources, licenses, release history, and known vulnerabilities.
   - For Rust, commit `Cargo.lock` for this application and use locked builds (`cargo --locked`) in CI and documented build commands where appropriate.
   - Run available checks such as `cargo audit` and `cargo deny`; review advisories, licenses, duplicate or unmaintained crates, and unexpected registry or Git sources.
   - Pin GitHub Actions to full commit SHAs, not mutable tags. Verify that each SHA belongs to the expected upstream repository and review action permissions.
   - Keep dependencies minimal. Prefer Rust standard-library or existing trusted project functionality when practical.

4. **Inspect code and build behavior.**
   - Review install scripts, build scripts, procedural macros, native code, plugins, and post-install hooks before use.
   - Look for unexpected network access, telemetry, credential or input collection, persistence, privilege escalation, shell execution, dynamic code loading, obfuscated payloads, and unexplained file or registry changes.
   - Check whether a dependency introduces binaries, DLLs, drivers, services, or additional download steps.
   - For this macro recorder, treat global keyboard and mouse capture as sensitive functionality. Keep it local, transparent, and limited to the application's explicit recording/playback behavior.

5. **Do not silently weaken the trust policy.**
   - Do not add a dependency or external executable merely because it is convenient or popular.
   - If provenance, ownership, maintenance, license compatibility, or security cannot be established, do not add or run it. Find a better-supported alternative or explain the unresolved risk before proceeding.
   - Ask for explicit approval before adding a component with significant unresolved security risk, elevated privileges, kernel-level access, broad network behavior, or opaque proprietary payloads.
   - Do not disable security checks, ignore advisories, or suppress warnings just to make a build pass. Any accepted exception must be narrowly scoped and documented with its reason and risk.

### Required review record

When adding or changing a third-party component, record in the relevant documentation or change summary:

- Component name, exact version or commit, and official source.
- Why it is needed and why the selected project is trusted.
- Maintenance and adoption signals checked (including GitHub popularity when applicable).
- License and compatibility review.
- Vulnerability/advisory checks performed and their date.
- Any binary provenance, signature, checksum, or antivirus checks actually performed.
- Remaining uncertainty. Never claim a scan or verification was performed if it was not.

### Build and release safety

- Prefer locked, reproducible dependency resolution and least-privilege CI.
- Do not run downloaded executables automatically as part of setup or build unless their provenance and purpose have been reviewed.
- Scan built release binaries and publish their SHA-256 hashes when release artifacts are introduced.
- Clearly distinguish source review, dependency vulnerability checks, binary reputation checks, and antivirus scanning; they are different checks and none alone proves a program is harmless.

These requirements apply to all contributors and automated agents working in this repository.
