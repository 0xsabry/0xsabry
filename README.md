<p align="center">
  <img src="assets/images/hero-desktop-static.png" width="100%" alt="Mohamed Sabry Hamdan — SOC Analyst L1 Candidate. Investigate. Analyze. Respond.">
</p>

<p align="center">
  <strong>Mohamed Sabry Hamdan</strong> &nbsp;·&nbsp; SOC Analyst L1 Candidate | Blue Team &amp; Digital Forensics<br/>
  <sub>Investigate. Analyze. Respond.</sub><br/>
  <sub>I build detection systems that turn raw telemetry into evidence — and evidence into decisions.</sub>
</p>

<!-- RUST-STATS:START -->
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./assets/stats-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="./assets/stats-light.svg" />
  <img alt="GitHub Stats" src="./assets/stats-light.svg" width="100%" />
</picture>
<!-- RUST-STATS:END -->

## 01 · Opening Transmission

```text
0xsabry@nightwatch:~$ whoami
mohamed sabry hamdan — blue team / dfir / egypt

0xsabry@nightwatch:~$ cat focus.txt
detection engineering · incident response · digital forensics · security automation

0xsabry@nightwatch:~$ ls ~/work
threatscopex/    soc-soar-lab/    dfir-cases/    ir-report-generator/
```

I'm early in this field and deliberate about how I build it: **labs first, evidence second, claims last.** Most of what I know comes from designing detection pipelines, writing my own tooling, and documenting investigations end to end — not from asserting expertise I haven't earned yet. My experience is training, labs, project leadership and part-time instruction, and every repository below states its own limits.

## 02 · Operational Focus

| Domain | Work in practice |
| :--- | :--- |
| **Blue team & SOC** | Log ingestion, alert triage, event correlation and evidence capture in isolated lab environments |
| **Detection engineering** | Sigma and YARA rules, behavioral chains, MITRE ATT&CK mapping, false-positive tuning |
| **DFIR** | Disk and memory artifacts, timeline reconstruction, IOC extraction, structured case reporting |
| **Security automation** | Python tooling, webhook integrations, active-response configuration, repeatable lab builds |
| **Network security** | Segmentation, VLAN / OSPF / ACL design, traffic analysis, management-plane hardening |

#### Field record

| Period | Role | Program |
| :--- | :--- | :--- |
| Dec 2026 – Present | AI and Cybersecurity Course · Remote | Military Academy for Postgraduate and Strategic Studies |
| 6–16 Dec 2026 · Completed | Strategic Studies and National Security Course | Military Academy for Postgraduate and Strategic Studies |
| May – Nov 2026 | ITI Cyber Security Training Program — Cybersecurity for Beginners on Mahara-Tech (May–Jun) · Networks Infrastructure Summer Bootcamp (Jul–Sep) · Capture the Flag Bootcamp with CyberTalents (Oct–Nov) — completed | ITI — Mahara-Tech · CyberTalents |
| Aug – Sep 2026 | SOC Training Program · FortiSIEM / FortiAnalyzer (60 + 12 hours) | NTI Cybersecurity Academy |
| Aug 2026 – present | Training & Technical Lead · volunteer — 1st place, IEEE MET CTF at GENESIS (Sep 2026; Web/Forensics/Malware, writeups + technical questioning); BlackHat MEA Qualification CTF 2026 rank #148, 1,500 points | Th3 N3ST |
| Oct 2025 – Sep 2026 | Cybersecurity Instructor | Zero to Aura |
| Nov 2025 – Jul 2026 | Forensics Investigator Programme — computer forensics process, disk/file systems, data acquisition, anti-forensics, Windows/Linux/Mac, network, database, malware, web and email forensics, chain of custody, capstone; plus employment skills (freelancing, business English, career mentoring) | DEPI (MCIT) |
| Nov 2024 – May 2025 | Cyber Security Incident Response Analyst Programme | DEPI (MCIT) |
| 12–17 Aug 2024 | Cyber Security Course (20 hours, on site, practical labs) — network basics, Linux basics, SQL hacking, penetration testing basics | The British University in Egypt (SCE) × IMPACT |

#### Education

**BSc Information Technology** · Egyptian E-Learning University (EELU) · 2022 – 2027 · final year
**GCI World — Global Consumer Intelligence (AI & Data Science)** · Matsuo-Iwasawa Laboratory, Graduate School of Engineering, University of Tokyo (online, Apr–Aug 2026, final assessment passed): Python, NumPy, Pandas, Matplotlib, supervised/unsupervised learning, model evaluation, feature engineering, SQL, time series, marketing & data science, competition and final assignment

## 03 · Selected Investigations

### CASE 01 — Distributed SOC & SOAR Lab
**Five-node detection and response lab, project lead** · `Wazuh` `Shuffle` `Tailscale`

> **Built** — Deployed and hardened the Wazuh manager across separate locations over a Tailscale mesh; authored six custom detection rules (100001–100006) with MITRE ATT&CK mappings and the iptables / netsh containment scripts. Teammate Omar Khaled built the Shuffle SOAR workflow (webhook intake, VirusTotal enrichment).
> **Honest limit** — End-to-end containment is a lab reference design; it has not been validated live.

**[Repository →](https://github.com/0xsabry/wazuh-shuffle-soar-soc-lab)**

### CASE 02 — ThreatScopeX
**Open-source DFIR & threat-detection platform** · `Python` `YARA` `Sigma` `STIX 2.1`

> **Built** — 57 detection categories, 30 correlation rules, 15 behavioral attack chains and 44 YARA rules, mapped to 50 MITRE ATT&CK techniques across 12 tactics; SigmaHQ corpus synchronization (runtime sync), STIX 2.1 export, forensic artifact parsers and process-graph analysis.

**[Repository →](https://github.com/0xsabry/ThreatScopeX)**

### CASE 03 — DFIR Case File: ISO-Delivered JavaScript Dropper
**Static forensic examination, case INC-2026-0306-001** · `Autopsy`

> **Built** — Documented double-extension spoofing, obfuscated JavaScript, WScript execution artifacts, registry persistence and Mark-of-the-Web bypass via the ISO container — with IOCs, negative findings and ATT&CK mapping. Nothing was executed.

**[Case report →](https://github.com/0xsabry/digital-forensics-malware-investigation)**

### CASE 04 — SOC Lab: Wazuh Alert Analysis
**339 events from a simulated SSH brute-force attack** · `Wazuh`

> **Built** — Detection, threat-hunting and reporting workflows; across three simulated scenarios, combined findings mapped to 12 MITRE ATT&CK techniques across six tactics.

**[Repository →](https://github.com/0xsabry/soc-lab-project)**

#### Also in the archive

| Repository | What it shows |
| :--- | :--- |
| [SOC Triage Toolkit](https://github.com/0xsabry/soc-triage-toolkit) | Alert-triage CLI: 29 synthetic events, 6 findings, 21 unit tests, real TShark/Suricata evidence |
| [Detection Rules Lab](https://github.com/0xsabry/detection-rules-lab) | 7 Sigma + 3 YARA rules, 43 labelled fixture cases, verified with real sigma-cli and YARA 4.5.0 |
| [IOC Enrichment Pipeline](https://github.com/0xsabry/ioc-enrichment-pipeline) | Offline IOC extraction/refang, STIX 2.1 + CSV export, 21 unit tests, stix2-validated |
| [Enterprise Network Hardening](https://github.com/0xsabry/enterprise-network-hardening-traffic-control) | ITI training project (Jul 2026): multi-VLAN, multi-area OSPF, extended ACLs, SSH-only management, five-scenario verification matrix |
| [IR Report Generator](https://github.com/0xsabry/IR-Report-Generator) | Zero-dependency browser tool for structured incident reports: timelines, IOCs, chain of custody, ATT&CK mapping |
| [Portfolio](https://mohamed-sabry-hamdan.vercel.app/) | The same evidence, presented for recruiters |

## 04 · Technical Arsenal — honestly tiered

| Tier | Tools |
| :--- | :--- |
| **Hands-on (labs & projects)** | Wazuh · YARA · Python · Linux · Autopsy · Wireshark · MITRE ATT&CK · Git |
| **Trained (structured programs)** | FortiSIEM · FortiAnalyzer · Splunk · Sigma · STIX 2.1 · Volatility · FTK Imager |
| **Networking & systems** | TCP/IP · VLAN · OSPF · Extended ACLs · DHCP · SSH hardening · Windows Server · Tailscale · Azure fundamentals |

#### Certifications & training

| Type | Credential |
| :--- | :--- |
| **Certification** | Microsoft SC-900 — Security, Compliance & Identity Fundamentals (Aug 2026, Certiport-verified) |
| **Professional certificate** | Google Cybersecurity Professional Certificate (Coursera, Jun 2025, Credly-verified) |
| **Selected training** | ITI Cyber Security Training Program · NTI SOC Academy · DEPI Incident Response · Cisco SOC · Splunk Security Operations · Palo Alto SecOps Fundamentals · Mahara-Tech Incident Handling · FortiSIEM 7.4 Analyst |

## 05 · Engineering Philosophy

**Evidence over narrative.** Logs record what happened. A report should never describe what I hoped happened.

**A detection must explain itself.** If a rule cannot say why it fired — and what it would miss — it isn't finished.

**Automate repetition, investigate exceptions.** Machines should handle the thousandth alert; a human should own the strange one.

## Living Systems — Rust × Python

This profile maintains itself. A Rust generator and a Python feed run daily in GitHub Actions; everything below is generated from live data, in light and dark variants that follow your GitHub theme.

### ♟️ Profile chess — the internet vs Rust

You play White, collectively. Open an issue titled `chess: e2e4` (UCI notation) and the Rust engine replies as Black, updates the board, and closes the issue with the result.

**[▶ Play a move](https://github.com/0xsabry/0xsabry/issues/new?title=chess%3A+e2e4&body=Replace+e2e4+in+the+title+with+your+move+in+UCI+notation+%28for+example+chess%3A+g1f3%29+and+submit.+The+Rust+engine+replies+as+Black.)**
&nbsp;·&nbsp; Opening shortcuts:
[e4](https://github.com/0xsabry/0xsabry/issues/new?title=chess%3A+e2e4) ·
[d4](https://github.com/0xsabry/0xsabry/issues/new?title=chess%3A+d2d4) ·
[Nf3](https://github.com/0xsabry/0xsabry/issues/new?title=chess%3A+g1f3) ·
[c4](https://github.com/0xsabry/0xsabry/issues/new?title=chess%3A+c2c4)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./assets/chess-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="./assets/chess-light.svg" />
  <img alt="Profile chess board" src="./assets/chess-light.svg" width="100%" />
</picture>

### Contribution topography

A year of activity as terrain — marching-squares contours over the contribution calendar, computed in Rust.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./assets/topo-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="./assets/topo-light.svg" />
  <img alt="Contribution topography" src="./assets/topo-light.svg" width="100%" />
</picture>

### Contribution city

The same year as a skyline: every day is a building, its height scaled by contributions.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./assets/city-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="./assets/city-light.svg" />
  <img alt="Contribution city" src="./assets/city-light.svg" width="100%" />
</picture>

### Contribution snake

The snake traverses the whole year and eats every active day, then loops. Pure SMIL animation generated in Rust — no JavaScript.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./assets/snake-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="./assets/snake-light.svg" />
  <img alt="Contribution snake" src="./assets/snake-light.svg" width="100%" />
</picture>

### Nightwatch SOC feed

Python distils the CISA Known Exploited Vulnerabilities catalog every day; Rust renders it.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./assets/soc-dark.svg" />
  <source media="(prefers-color-scheme: light)" srcset="./assets/soc-light.svg" />
  <img alt="Nightwatch SOC feed" src="./assets/soc-light.svg" width="100%" />
</picture>

<details>
<summary><strong>How does this profile maintain itself?</strong></summary>

<br/>

- **Rust** (`profile-card/`) queries the GitHub GraphQL API and renders every card as a self-contained animated SVG — stats, marching-squares topography, the contribution city and snake, the SOC feed, and the chess board with its engine.
- **Python** (`scripts/fetch_soc.py`) distils the CISA Known Exploited Vulnerabilities catalog into the data the Rust renderer consumes.
- **GitHub Actions** regenerates the cards daily at 00:00 UTC and answers chess moves from issues, committing only when something actually changed.
- Animation is CSS/SMIL inside the SVGs themselves, and every card honours `prefers-reduced-motion`.

</details>

## 06 · Contact

**Based in Egypt — open to SOC Analyst L1, Junior Security Analyst and SOC-track internship roles, including remote roles that accept Egypt-based applicants.** [Download my CV (PDF)](https://mohamed-sabry-hamdan.vercel.app/cv/Mohamed-Sabry-Hamdan-SOC-Analyst-L1-CV.pdf).

[LinkedIn](https://www.linkedin.com/in/mohamed-sabry-hamdan/) &nbsp;·&nbsp; [Portfolio](https://mohamed-sabry-hamdan.vercel.app/)
