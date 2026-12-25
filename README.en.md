<p align="center"><img src="docs/copertina.jpg" alt="Flashpoint" width="100%"></p>

<p align="center">
  <img src="https://img.shields.io/badge/version-0.7.1-ff5b45?style=for-the-badge&labelColor=14100f" alt="version 0.7.1">
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-b07b45?style=for-the-badge&labelColor=14100f" alt="Windows 10 | 11">
  <img src="https://img.shields.io/badge/Rust-Tauri%202-b07b45?style=for-the-badge&labelColor=14100f&logo=rust&logoColor=white" alt="Rust, Tauri 2">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-b07b45?style=for-the-badge&labelColor=14100f" alt="MIT"></a>
</p>

<p align="center">
  <a href="https://github.com/dravenbrigadier/flashpoint/releases/latest"><b>Download the latest version</b></a> ·
  <a href="README.md">Italiano</a>
</p>

---

**Flashpoint** gathers news from free sources, Italy first and then the world, and groups the articles that cover the same event. A Windows 10 and 11 program written in Rust with Tauri 2. The interface is in Italian.

<table>
<tr>
<td width="50%"><img src="docs/schermate/01-prima-pagina.jpg" alt="Front page: Italy lights up where the news is"><p align="center"><sub>Front page: Italy lights up where the news is</sub></p></td>
<td width="50%"><img src="docs/schermate/02-notizia.jpg" alt="The same story across outlets"><p align="center"><sub>The same story across outlets</sub></p></td>
</tr>
<tr>
<td><img src="docs/schermate/03-mondo.jpg" alt="World news"><p align="center"><sub>World news</sub></p></td>
<td><img src="docs/schermate/04-riepilogo.jpg" alt="The daily summary"><p align="center"><sub>The daily summary</sub></p></td>
</tr>
</table>

News and outlets shown in the pictures are invented.

## Features

- **Front page** ordered by how many outlets cover a story and how recent it is.
- **Map** of Italy at night, brighter where there is news. Click a region to filter; a world map covers foreign news.
- **Side by side**: every story opens with each outlet's version and a link to the article.
- **Your interests**: regions and words to follow, words to hide, topics and sources to switch on or off, your own feeds.
- **Live data**: earthquakes, civil protection alerts, world emergencies, exploited vulnerabilities, euro exchange rates.
- **Daily summary** to read, print or save as PDF.
- **Ask the news**: type a question in the search box and press Enter. The local AI searches the last two weeks and answers with links to the articles.
- **Sentinels**: describe a subject in plain words; the AI reads every story, flags the right ones and says why.
- **Compare outlets**: what they agree on, what only one reports and where they differ. Numbers and names are checked against the cited articles without AI.
- **Cyber register**, kept for a year: who was hit, sector, attacker, method, CVE, and whether the flaw is in CISA's exploited catalogue. Names not found in the article are left blank.
- **Story thread**: how a story developed over the last 14 days and what is new since you read it. Followed stories keep collecting developments for as long as you want.
- **Blind spots**: world news covered only by the foreign press or only by the Italian press, among the outlets Flashpoint reads.
- **Optional local AI** for these, summaries and translated headlines: any service with OpenAI or Anthropic endpoints, such as Basalt, Strata, Ollama and LM Studio. The app finds services on this computer, tests them with a real question and says why a connection fails. Everything else works without it.
- **For AI agents**: a built-in read-only MCP server (`http://127.0.0.1:8717/mcp`, protocol 2024-11-05 to 2026-07-28) that runs while the app is open, with thirteen tools for Hermes, Claude Code and other agents. The same tools are available over plain HTTP under `/api/`, described in `/openapi.json`. Local only by default; home network access needs a key.
- **Updates**: checks for a new version once a day, verifies the file's hash, updates and reopens. It can be turned off.

## Sources and terms

The list is in [`assets/fonti.json`](assets/fonti.json). Headlines and summaries belong to their publishers and are read and stored only on the user's computer. Some publishers, such as ANSA, allow their feeds only for individuals and non-profit bodies, inside an RSS reader and not on websites. Data providers and licences are listed in the [Italian README](README.md#fonti).

## Build

On Windows run `build.bat` (needs [Rust](https://rustup.rs) with the Visual Studio tools). On Linux, `tools/windows.sh` cross-compiles the program and the installer. Since 0.7.1, release installers are built by GitHub on Windows from this code; check one with `gh attestation verify <file> --repo dravenbrigadier/flashpoint`. Tests: `cargo test --lib --tests`.

## Origin

Inspired by [World Monitor](https://github.com/koala73/worldmonitor). Flashpoint is written from scratch and contains none of its code. [MIT licence](LICENSE).
