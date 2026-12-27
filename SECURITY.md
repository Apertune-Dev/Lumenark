# Security Policy

This policy explains how to report security vulnerabilities in Lumenark and how
maintainers handle them. It covers the desktop application, headless MCP server,
official plugins and tooling, release automation, and this repository.

## Supported Versions

| Version | Support |
| --- | --- |
| `main` branch | Security reports and fixes accepted |
| Latest published release | Security reports and fixes accepted |
| Older releases | Best effort; backports are not guaranteed |

Include the version or commit you tested. Fixes are developed on `main`, and the
security advisory will identify affected releases and available upgrades. See the
[roadmap](docs/roadmap.md) for current development status.

## Reporting a Vulnerability

Use [GitHub private vulnerability reporting](https://github.com/Apertune-Dev/Lumenark/security/advisories/new).
This gives maintainers a private channel to investigate the report with you.

**Do not report a suspected vulnerability in a public issue, discussion, pull
request, or commit.** Do not publish exploit details while the report is being
investigated.

Include as much of the following as you can:

- the Lumenark version or commit, installation method, operating system, and
  architecture;
- the affected component, such as photo decoding, import/export, the catalog,
  plugins, AI providers, or the MCP server;
- steps to reproduce, expected behavior, and observed behavior;
- the security impact and any prerequisites, including what file, plugin, model,
  configuration, or MCP client a victim must open or trust;
- relevant logs or a proof of concept that demonstrates the impact safely.

Use synthetic data or copies for testing. Never attach private photographs,
catalogs, API keys, tokens, passwords, or other credentials. Redact personal
paths and identifying information from logs. Do not test against other users'
data or systems.

## What Happens Next

1. A maintainer reviews the private report and may ask for more information.
2. Maintainers reproduce and assess the issue, then coordinate a fix, mitigation,
   and appropriate tests. Response and fix times depend on severity and
   complexity; no fix date is guaranteed.
3. Maintainers document affected versions, mitigations, and the resolution in a
   security advisory. Reporters are credited unless they prefer to remain
   anonymous.
4. If the report is not accepted as a security vulnerability, maintainers explain
   the decision through the private advisory.

We ask reporters to allow reasonable time for a fix or mitigation before public
disclosure. Coordinate the disclosure date through the private advisory,
especially when the issue affects user data or is already being exploited.

## Scope

Examples of in-scope issues include:

- modification or deletion of original photos outside the explicit, confirmed
  file-removal workflow;
- arbitrary file access or code execution caused by a crafted photo, sidecar,
  catalog, preset, template, model, or plugin;
- a plugin sandbox escape or a bypass of its memory or time limits;
- exposure of API keys, private photographs, catalogs, or metadata, including
  sending photos to a hosted AI provider without the required user opt-in;
- a bypass of MCP read-only, validation, audit, or file-safety boundaries;
- a crafted input that crashes or hangs the application or MCP server;
- a vulnerability in official packages, release workflows, or dependency update
  automation.

Usually out of scope are:

- vulnerabilities in third-party services, operating systems, system codecs, or
  camera libraries that Lumenark does not control; report those upstream.
  Vulnerabilities in Lumenark's integration or bundled dependencies remain in
  scope;
- attacks that require prior control of the user's operating-system account or
  deliberate execution of untrusted native software outside Lumenark's plugin
  sandbox;
- social engineering, spam, physical attacks, and reports based only on generic
  best practices or unverified automated scanner output without a plausible
  security impact.

For the intended trust boundaries, see the [MCP server safety model](docs/mcp-server.md#safety-and-follow-up-phases),
[plugin guide](docs/plugins.md), and [AI security considerations](docs/ai-integration.md#security-considerations).
These documents describe design intentions and current boundaries, not a guarantee
that vulnerabilities are impossible.
