<h1 align="center">Windsurf Rules - Curated AI Rule Files on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-2b8a3e?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><i>Windsurf Rules, AI coding conventions, Windsurf assistant, project standards, Windows setup</i></p>

<p align="center"><img src="./assets/cover.png" alt="Windsurf Rules on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Quick Setup for Windows</h2>

<p align="center">
  <a href="https://raniaalmeida54.github.io/windsurf-rules/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A staff engineer at a small Windows-based product studio, using Windsurf Rules for about a year. The work is legacy C# and Python services that pass through several hands, so shared conventions matter more than clever code.

## Opening question

> Q: What does Windsurf Rules look like in your average day?
​
The first thing I do after opening a repo is check `.windsurfrules` in the workspace root. That file is the contract. If the AI coder drifts, nine times out of ten the rule file is stale or missing a section, so fixing rules is usually faster than fixing the generated code.

## On the workflow
​
> Q: How do you start a project with it?

I copy the relevant rules file from the curated collection into the workspace root, then trim it down. The default set is bigger than any single repo needs. Deleting lines early is easier than apologizing for them when the assistant suggests a pattern that does not belong here.

> Q: What does the middle of a working session look like?
​
When the assistant starts suggesting something off-standard, I open the rule file next to the editor and add the missing convention. That edit takes a minute and immediately changes the next few suggestions. The rule file becomes a living document rather than an artifact drafted once.

> Q: How do you finish and hand off a project?

Before the last commit I run a quick check of every `.windsurfrules` in the repo, including per-workspace overrides. If a rule no longer reflects how the project actually works, I delete it. Leaving wrong rules behind is worse than leaving none; the next person trusts them.

## Hot takes

| Topic | Hot take |
|---|---|
| Rule file size | Smaller is better, every line earns its place |
| Per-workspace overrides | Worth the setup, avoid one giant global file |
| Auto-generated rules | Quick draft, never final |
| AI code review | Useful, still needs a human read |
| Rule comments | Worth keeping, they explain future decisions |
​
## Closing question

> Q: What would you tell someone starting with Windsurf Rules today?

Adopt the workspace-root `.windsurfrules` file on day one, before writing any code. Not a fancy file, just five to ten lines describing how the team actually works. Skipping that step means the assistant learns your codebase from whatever it happens to see first.

## Notes

Windsurf and Windsurf Rules are referenced here as trade names of their respective owners. Rule file formats and per-workspace behavior may differ across released builds, so verify specifics against the current product documentation.

<!-- m:205a5d0c4a -->

