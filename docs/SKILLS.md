# Skills: 1,721 commands from 100 popular repositories

A skill is a page of instructions that teaches an assistant one job well: designing a page, reviewing code, writing a plan. Fenvyr can call 1,721 skills that were written for Claude Code and Codex, from 100 of the most starred repositories on GitHub. Type a slash and the name.

## Call a skill

In the terminal app or the app window:

```text
/frontend-design a landing page for a coffee shop
/brainstorming an app that helps me learn Spanish
/humanizer In today's fast-paced world, innovation is key.
```

From a script:

```bash
fenvyr frontend-design "a landing page for a coffee shop"
```

If the request names a file of your project, the file is read too: `/NAME src/cart.js find the bug`.

## Find a skill

| Type | To |
|---|---|
| `/` and a few letters | see the commands that start with them |
| `/skills` | see every repository |
| `/skills landing page` | search names and descriptions |
| `/skills superpowers` | see the skills of one repository |

When two repositories have a skill of the same name, the first one in the table below gets the short name. The other is called with its repository in front, as in `/mattpocock:NAME`. That longer form works for every skill.

## What happens when you call one

1. The first call downloads one text file, the `SKILL.md`, from GitHub. GitHub sees that download, as with any page you open. Your question and your code are not in it.
2. The file is kept in `~/.fenvyr/skills`, so later calls work without the internet. Delete the folder to remove the saved skills.
3. The text goes to the model you use, together with your request.

Every skill is fixed to one exact commit. If its author changes it later, nothing changes for you until this list is checked again.

## What does not work

- **Scripts, hooks and tools are never downloaded or run.** A skill that needs them gives you its advice, and the commands to run yourself.
- **Long skills are cut.** A model on your computer gets the first 7,000 characters of a skill, because a long text takes minutes to read on an older laptop. Almost half of the skills are longer, and the answer says when one was cut. The cloud models get 30,000 characters.
- **Small models follow long instructions less well** than the large ones these skills were written for.

The skills belong to their authors and keep their own licenses. Fenvyr contains a list of them and not their texts. Being in the list does not mean that an author supports Fenvyr.

## The repositories

Stars as GitHub showed them on 2 January 2027.

| Repository | Stars | Skills | License | About |
|---|---:|---:|---|---|
| [anthropics/skills](https://github.com/anthropics/skills) | 214,270 | 19 | not stated | Public repository for Agent Skills |
| [openai/codex](https://github.com/openai/codex) | 140,988 | 7 | Apache-2.0 | Coding agent that runs in your terminal |
| [anthropics/claude-plugins-official](https://github.com/anthropics/claude-plugins-official) | 51,094 | 40 | Apache-2.0 | Official, Anthropic-managed directory of high quality Claude Code Plugins. |
| [anthropics/financial-services](https://github.com/anthropics/financial-services) | 42,798 | 40 | Apache-2.0 | Audit a spreadsheet for formula accuracy, errors, and common mistakes. Scopes to a selected range, a single… |
| [anthropics/knowledge-work-plugins](https://github.com/anthropics/knowledge-work-plugins) | 38,848 | 40 | Apache-2.0 | Open source repository of plugins primarily intended for knowledge workers to use in Claude Cowork |
| [openai/skills](https://github.com/openai/skills) | 30,954 | 40 | not stated | Skills Catalog for Codex |
| [openai/plugins](https://github.com/openai/plugins) | 13,824 | 40 | not stated | OpenAI Plugins |
| [mattpocock/skills](https://github.com/mattpocock/skills) | 364,679 | 39 | MIT | Skills for Real Engineers. Straight from my .agents directory. |
| [obra/superpowers](https://github.com/obra/superpowers) | 346,960 | 15 | MIT | An agentic skills framework & software development methodology that works. |
| [affaan-m/ECC](https://github.com/affaan-m/ECC) | 333,114 | 40 | MIT | The agent harness performance optimization system. Skills, instincts, memory, security, and research-first development for Claude Code, Codex… |
| [multica-ai/andrej-karpathy-skills](https://github.com/multica-ai/andrej-karpathy-skills) | 244,498 | 1 | not stated | A single CLAUDE.md file to improve Claude Code behavior, derived from Andrej Karpathy's observations on LLM coding pitfalls. |
| [firecrawl/firecrawl](https://github.com/firecrawl/firecrawl) | 228,246 | 5 | AGPL-3.0 | Firecrawl is the knowledge infrastructure to make your agents smarter. It connects your agents to the web, and to Alexandria, our library of… |
| [DietrichGebert/ponytail](https://github.com/DietrichGebert/ponytail) | 223,794 | 7 | MIT | Makes your AI agent think like the laziest senior dev in the room. The best code is the code you never wrote. |
| [nextlevelbuilder/ui-ux-pro-max-skill](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill) | 177,922 | 7 | MIT | An AI skill that provides design intelligence for building professional UI/UX across multiple platforms. |
| [garrytan/gstack](https://github.com/garrytan/gstack) | 146,818 | 40 | MIT | Ship agent-written code you can trust: review, QA, a destructive-command guard and PRs that carry their own evidence, for Claude Code and other… |
| [Leonxlnx/taste-skill](https://github.com/Leonxlnx/taste-skill) | 136,261 | 17 | MIT | Agent skills that give coding agents taste: art direction, reference images and a browser check instead of generic AI pages |
| [pbakaus/impeccable](https://github.com/pbakaus/impeccable) | 135,078 | 1 | Apache-2.0 | The design vocabulary for your coding agent. Steer with polish and bolder, review with critique and audit, catch AI slop before it ships. |
| [JuliusBrussee/caveman](https://github.com/JuliusBrussee/caveman) | 129,875 | 22 | Apache-2.0 | why use many token when few token do trick. Skill + local proxy for coding agents: shorter answers, smaller tool output, every original recoverable. |
| [addyosmani/agent-skills](https://github.com/addyosmani/agent-skills) | 127,863 | 26 | MIT | Production-grade engineering skills for AI coding agents. |
| [thedotmack/claude-mem](https://github.com/thedotmack/claude-mem) | 124,882 | 40 | Apache-2.0 | Persistent Context Across Sessions for Every Agent – Captures everything your agent does during sessions, compresses it with AI, and injects… |
| [browser-use/browser-use](https://github.com/browser-use/browser-use) | 124,838 | 6 | MIT | Stealth browser infrastructure for AI agents. |
| [heygen-com/hyperframes](https://github.com/heygen-com/hyperframes) | 118,164 | 24 | Apache-2.0 | Open-source AI video editor: edit your footage, create and remake any video with Claude Code, Codex or HyperFrames Studio app. Write HTML, render… |
| [tt-a1i/archify](https://github.com/tt-a1i/archify) | 116,756 | 6 | Apache-2.0 | Turn any idea, plan, or codebase into an interactive diagram or one-page answer: 10 diagram types, Architecture Diagnosis, Story video and PR… |
| [cloudflare/security-audit-skill](https://github.com/cloudflare/security-audit-skill) | 91,666 | 1 | MIT | A coding-agent skill for multi-phase security audits with independently verified, machine-readable findings |
| [mvanhorn/last30days-skill](https://github.com/mvanhorn/last30days-skill) | 89,335 | 1 | MIT | The #1 agentic social search engine. AI agent skill that researches any topic across Reddit, X, YouTube, TikTok, HN, Polymarket & 15+ sources. |
| [hugohe3/ppt-master](https://github.com/hugohe3/ppt-master) | 88,041 | 1 | MIT | AI turns documents or topics into real, native PowerPoint decks—with native shapes, transitions and animations, data-backed charts and tables on… |
| [blader/humanizer](https://github.com/blader/humanizer) | 86,529 | 1 | MIT | Agent skill that removes signs of AI-generated writing from text |
| [cathrynlavery/diagram-design](https://github.com/cathrynlavery/diagram-design) | 85,102 | 2 | MIT | Editorial diagram design for Claude Code, Codex, GitHub Copilot, Cursor, Factory Droid, Qoder, and Pi. 54 diagram types. Self-contained HTML + SVG… |
| [ComposioHQ/awesome-claude-skills](https://github.com/ComposioHQ/awesome-claude-skills) | 82,630 | 40 | not stated | A curated list of awesome Claude Skills, resources, and tools for customizing Claude AI workflows |
| [Fission-AI/OpenSpec](https://github.com/Fission-AI/OpenSpec) | 78,179 | 17 | MIT | Spec-driven development (SDD) for AI coding assistants. |
| [shanraisshan/claude-code-best-practice](https://github.com/shanraisshan/claude-code-best-practice) | 77,552 | 9 | MIT | from vibe coding to agentic engineering - practice makes claude perfect |
| [thedaviddias/Front-End-Checklist](https://github.com/thedaviddias/Front-End-Checklist) | 75,128 | 40 | MIT | 🗂 The essential checklist for modern web development, for humans and AI agents |
| [Nutlope/hallmark](https://github.com/Nutlope/hallmark) | 74,196 | 1 | MIT | Anti-AI-slop design skill for Claude Code, Cursor, and Codex. |
| [coreyhaines31/marketingskills](https://github.com/coreyhaines31/marketingskills) | 70,575 | 40 | MIT | Marketing skills for Claude Code and AI agents. CRO, copywriting, SEO, analytics, and growth engineering. |
| [emilkowalski/skills](https://github.com/emilkowalski/skills) | 69,929 | 18 | MIT | Skills for Designers and Engineers. |
| [ayghri/i-have-adhd](https://github.com/ayghri/i-have-adhd) | 68,402 | 1 | MIT | A skill to stop your coding agent from burying the answer. ADHD-friendly output. |
| [upstash/context7](https://github.com/upstash/context7) | 67,250 | 4 | MIT | Context7 Platform -- Up-to-date docs for AI agents |
| [ChromeDevTools/chrome-devtools-mcp](https://github.com/ChromeDevTools/chrome-devtools-mcp) | 65,119 | 8 | BSD-3-Clause | Chrome DevTools for coding agents |
| [K-Dense-AI/scientific-agent-skills](https://github.com/K-Dense-AI/scientific-agent-skills) | 62,376 | 40 | MIT | Turn any AI agent into an AI Scientist. The #1 Agent Skills library for science, used by 250,000+ scientists worldwide. 177 ready-to-use validated… |
| [Imbad0202/academic-research-skills](https://github.com/Imbad0202/academic-research-skills) | 62,360 | 5 | its own | Academic Research Skills for Claude Code: research → write → review → revise → finalize |
| [obsidianmd/obsidian-skills](https://github.com/obsidianmd/obsidian-skills) | 60,425 | 7 | MIT | Teach your agent to use Obsidian and open formats including Markdown, Bases, JSON Canvas. |
| [vercel-labs/skills](https://github.com/vercel-labs/skills) | 46,080 | 3 | MIT | The open agent skills tool - npx skills |
| [wshobson/agents](https://github.com/wshobson/agents) | 44,339 | 40 | MIT | Marketplace of plugins, agents, skills, and commands for Claude Code, Codex, Cursor, OpenCode, Antigravity, GitHub Copilot, and Pi, written once in… |
| [github/awesome-copilot](https://github.com/github/awesome-copilot) | 42,613 | 40 | MIT | Community-contributed instructions, agents, skills, and configurations to help you make the most of GitHub Copilot. |
| [alchaincyf/nuwa-skill](https://github.com/alchaincyf/nuwa-skill) | 41,747 | 1 | MIT | 你想蒸馏的下一个员工，何必是同事。蒸馏任何人的思维方式——心智模型、决策启发式、表达DNA。Distill how anyone thinks. |
| [virgiliojr94/book-to-skill](https://github.com/virgiliojr94/book-to-skill) | 41,474 | 1 | MIT | Turn books and documents into structured, on-demand Agent Skills — ready to study, reference, and apply knowledge across AI agents. |
| [AgriciDaniel/claude-seo](https://github.com/AgriciDaniel/claude-seo) | 37,474 | 33 | MIT | Universal SEO skill for Claude Code. 30 sub-skills + 20 sub-agents covering technical SEO, E-E-A-T, schema, GEO/AEO, agent readiness (Lighthouse… |
| [vercel-labs/agent-skills](https://github.com/vercel-labs/agent-skills) | 36,629 | 9 | not stated | Vercel's official collection of agent skills |
| [heydamir/unslop](https://github.com/heydamir/unslop) | 36,318 | 1 | CC-BY-4.0 | A Claude skill that turns vibecoded, AI-looking UI into a designed interface |
| [zarazhangrui/frontend-slides](https://github.com/zarazhangrui/frontend-slides) | 35,399 | 1 | MIT | Create beautiful slides on the web using a coding agent's frontend skills |
| [wheresryan22/anatomy](https://github.com/wheresryan22/anatomy) | 33,708 | 1 | MIT | An agent skill for creating detailed, interactive isometric illustrations of real-world machines and complex systems. Generates polished SVGs with… |
| [googleworkspace/cli](https://github.com/googleworkspace/cli) | 32,990 | 40 | Apache-2.0 | Community CLI for Google Workspace APIs. |
| [alirezarezvani/claude-skills](https://github.com/alirezarezvani/claude-skills) | 31,840 | 40 | MIT | 410 Claude Code skills & agent skills & plugins (120+ Agents, custom commands, 410+ skills, customizable references, scripts)for Claude Code, Codex… |
| [phuryn/pm-skills](https://github.com/phuryn/pm-skills) | 29,166 | 40 | MIT | PM Skills Marketplace: 100+ agentic skills, commands, and plugins — from discovery to strategy, execution, launch, and growth. |
| [OthmanAdi/planning-with-files](https://github.com/OthmanAdi/planning-with-files) | 28,919 | 7 | MIT | Planning with Files (PWF) is a Markdown planning skill for AI coding agents. Resume work after a context reset, keep parallel tasks separate and… |
| [JimLiu/baoyu-skills](https://github.com/JimLiu/baoyu-skills) | 28,891 | 23 | MIT | Analyzes article structure, identifies positions requiring visual aids, generates illustrations with Type ×… |
| [google/elephant-goldfish-model](https://github.com/google/elephant-goldfish-model) | 28,843 | 10 | Apache-2.0 | Open-source plugin for designing and reviewing software with agents |
| [google/skills](https://github.com/google/skills) | 28,073 | 40 | Apache-2.0 | Agent Skills for Google products and technologies |
| [titanwings/distilly](https://github.com/titanwings/distilly) | 27,571 | 1 | MIT | Distilly — Distill how they think into reusable Skills for any Agent or Bot. Formerly Colleague Skill（原同事 Skill）. |
| [latent-spaces/brag](https://github.com/latent-spaces/brag) | 25,433 | 2 | MIT | You built it. Now brag. Turn the project you just created into a short, shareable launch video with one command. |
| [janestreet/agent_skills](https://github.com/janestreet/agent_skills) | 24,096 | 1 | MIT | Agent skills |
| [wanshuiyin/Auto-claude-code-research-in-sleep](https://github.com/wanshuiyin/Auto-claude-code-research-in-sleep) | 21,610 | 40 | MIT | ARIS ⚔️ (Auto-Research-In-Sleep) — Lightweight Markdown-only skills for autonomous ML research: cross-model review loops, idea discovery, and… |
| [greensock/gsap-skills](https://github.com/greensock/gsap-skills) | 20,894 | 8 | MIT | Official AI skills for GSAP. These skills teach AI coding agents how to correctly use GSAP (GreenSock Animation Platform), including best practices… |
| [composio-community/awesome-codex-skills](https://github.com/composio-community/awesome-codex-skills) | 17,719 | 40 | not stated | A curated list of practical Codex skills for automating workflows across the Codex CLI and API. |
| [nidhinjs/prompt-master](https://github.com/nidhinjs/prompt-master) | 17,674 | 1 | MIT | A Claude skill that writes the accurate prompts for any AI tool. Zero tokens or credits wasted. Full context and memory retention |
| [AgriciDaniel/claude-obsidian](https://github.com/AgriciDaniel/claude-obsidian) | 17,438 | 15 | MIT | Self-organizing AI second brain for Obsidian + Claude Code. Drop any source and Claude reads, links, and files it into one connected knowledge graph… |
| [Leonxlnx/cinetic](https://github.com/Leonxlnx/cinetic) | 17,326 | 2 | MIT | Cinematic launch films and motion design from code, directed by your coding agent. |
| [0x0funky/agent-sprite-forge](https://github.com/0x0funky/agent-sprite-forge) | 16,655 | 5 | MIT | Agent skills that make 2D game assets: pixel art characters, spritesheets, character animation, tilemaps, effects and whole games you can play in… |
| [RinDig/icm-architect](https://github.com/RinDig/icm-architect) | 16,544 | 1 | MIT | Agent skill: design any process, idea, or problem into an ICM workspace (folder structure as agent architecture), or restructure an existing folder… |
| [yusufkaraaslan/Skill_Seekers](https://github.com/yusufkaraaslan/Skill_Seekers) | 15,590 | 2 | MIT | Convert documentation websites, GitHub repositories, and PDFs into Claude AI skills with automatic conflict detection |
| [Orchestra-Research/AI-Research-SKILLs](https://github.com/Orchestra-Research/AI-Research-SKILLs) | 15,577 | 40 | MIT | Comprehensive open-source library of AI research and engineering skills for any AI model. Package the skills and your claude code/codex/gemini agent… |
| [MengTo/Skills](https://github.com/MengTo/Skills) | 14,981 | 40 | MIT | Agent skills for designers and builders using Codex, Claude, Cursor, and other AI coding agents. At DesignCode, I teach courses on using AI tools to… |
| [jakubkrehel/skills](https://github.com/jakubkrehel/skills) | 14,863 | 17 | MIT | A collection of agent skills that help you build great interfaces. |
| [patch-gg/pixelfx](https://github.com/patch-gg/pixelfx) | 14,785 | 1 | MIT | 244 pixel art effects, every one a small piece of code. Plus a Claude Code skill to make your own. |
| [DeadInternetStudios/100x-engineer-skill](https://github.com/DeadInternetStudios/100x-engineer-skill) | 13,433 | 15 | MIT | 100x is a skill by a former Cursor engineer that turns prompts into formally verified, production-ready code |
| [Ryze-AI-Adgent/open-seo-mcp-claude-skills](https://github.com/Ryze-AI-Adgent/open-seo-mcp-claude-skills) | 13,247 | 8 | MIT | Claude skills for SEO audits, keyword research, rank tracking, and AI referral analysis using the Ryze AI MCP connector. |
| [Jakeschincariol/youtube-agent-skill](https://github.com/Jakeschincariol/youtube-agent-skill) | 12,937 | 11 | MIT | Eleven Claude skills that run a YouTube channel: scripts off 21 hook formulas with a scored hook, title and thumbnail linted as one pairing, an edit… |
| [Jeffallan/claude-skills](https://github.com/Jeffallan/claude-skills) | 12,865 | 40 | MIT | 71 Specialized Skills for Full-Stack Developers. Transform Claude Code into your expert pair programmer. |
| [zubair-trabzada/geo-seo-claude](https://github.com/zubair-trabzada/geo-seo-claude) | 12,644 | 16 | MIT | GEO-first SEO skill for Claude Code. Comprehensive AI search optimization for any website — citability scoring, AI crawler analysis, brand… |
| [AgriciDaniel/claude-ads](https://github.com/AgriciDaniel/claude-ads) | 12,237 | 34 | MIT | Claude-first paid-media operations skill for Claude Code across 12 ad platforms (Google, Meta, YouTube, LinkedIn, TikTok, Microsoft, Apple, Amazon… |
| [nicobailon/visual-explainer](https://github.com/nicobailon/visual-explainer) | 12,015 | 1 | MIT | Agent skill that generates rich HTML pages or slide decks for diagrams, diff reviews, plan audits, data tables, and project recaps |
| [huggingface/skills](https://github.com/huggingface/skills) | 11,606 | 23 | Apache-2.0 | Give your agents the power of the Hugging Face ecosystem |
| [Agents365-ai/drawio-skill](https://github.com/Agents365-ai/drawio-skill) | 11,559 | 1 | its own | Agent skill that turns natural language, code, Terraform/K8s, Docker Compose, CI pipelines, SQL, OpenAPI, AsyncAPI, Protobuf and GraphQL into… |
| [remotion-dev/skills](https://github.com/remotion-dev/skills) | 10,753 | 14 | its own | Agent Skills |
| [arjun988/blender-skills](https://github.com/arjun988/blender-skills) | 10,655 | 40 | MIT | 94 specialist Blender skills for Cursor, Claude Code, Kiro & Codex -> MCP-powered production pipeline from blockout to engine export. |
| [backnotprop/pstack](https://github.com/backnotprop/pstack) | 10,627 | 40 | MIT | Use pstack with claude, codex, pi, antigravity - Skills and principles for rigorous AI-assisted engineering |
| [kaankiziltug/logo-design-skill](https://github.com/kaankiziltug/logo-design-skill) | 10,606 | 1 | MIT | A comprehensive logo-design skill for Claude, Gemini CLI, Codex and other AI agents: principles, process, SVG craft, testing tools and a 1,400+ logo… |
| [ScrapeCreators/social-media-research-skills](https://github.com/ScrapeCreators/social-media-research-skills) | 10,529 | 13 | MIT | AI agent skills for social media research. Outlier posts, comment mining, competitor teardowns, ad libraries & trends across TikTok, Instagram… |
| [ykdojo/claude-code-tips](https://github.com/ykdojo/claude-code-tips) | 10,477 | 9 | its own | 45+ tips for getting the most out of Claude Code, from basics to advanced - includes a custom status line script and Claude Code running itself in a… |
| [Ryze-AI-Adgent/marketing-engineering-skills](https://github.com/Ryze-AI-Adgent/marketing-engineering-skills) | 10,317 | 40 | not stated | Claude skills for marketing: 49 free marketing skills for Claude Code and claude.ai (Google Ads, Meta Ads, SEO, AI visibility) + the Ryze Google Ads… |
| [diet103/claude-code-infrastructure-showcase](https://github.com/diet103/claude-code-infrastructure-showcase) | 10,071 | 5 | MIT | Examples of my Claude Code infrastructure with skill auto-activation, hooks, and agents |
| [sergebulaev/linkedin-skills](https://github.com/sergebulaev/linkedin-skills) | 9,947 | 13 | MIT | Claude skills for LinkedIn. 12 Claude Code and Codex skills that write human-sounding LinkedIn posts, craft comments that get noticed, analyze your… |
| [revfactory/harness](https://github.com/revfactory/harness) | 9,498 | 2 | Apache-2.0 | A meta-skill that designs domain-specific agent teams, defines specialized agents, and generates the skills they use. |
| [Master-cai/Research-Paper-Writing-Skills](https://github.com/Master-cai/Research-Paper-Writing-Skills) | 9,335 | 1 | MIT | Skill package for ML/CV/NLP paper writing, curated and adapted from Prof. Peng Sida's open notes for Codex, Claude Code, and Gemini. |
| [trailofbits/skills](https://github.com/trailofbits/skills) | 9,262 | 40 | CC-BY-SA-4.0 | Trail of Bits skills for security research, vulnerability detection, and audit workflows |
| [google-gemini/gemini-skills](https://github.com/google-gemini/gemini-skills) | 8,976 | 6 | Apache-2.0 | Skills for the Gemini API, SDK and model/agent interactions |
| [automazeio/ccpm](https://github.com/automazeio/ccpm) | 8,528 | 1 | MIT | Project management skill system for Agents that uses GitHub Issues and Git worktrees for parallel agent execution. |
| [deanpeters/Product-Manager-Skills](https://github.com/deanpeters/Product-Manager-Skills) | 8,522 | 40 | its own | Product Management skills framework built on battle-tested methods for Claude Code, Cowork, Codex, and AI agents. |
| [AIScientists-Dev/academic-humanizer](https://github.com/AIScientists-Dev/academic-humanizer) | 8,279 | 1 | its own | Strip AI-writing tells from papers and grant proposals (NSF/NIH), while keeping scholarly voice and tying claims to evidence. A skill for Claude… |
| [htdt/godogen](https://github.com/htdt/godogen) | 7,999 | 2 | MIT | Skills for Claude Code, Codex and Antigravity to build games, and anything else a game engine renders well |

## Every skill

### anthropics/skills

Public repository for Agent Skills. [The version Fenvyr uses](https://github.com/anthropics/skills/tree/719bc4d770751e89b8937629f83a2f87bcdef070).

| Call | What it does |
|---|---|
| `/academy-guide` | Stop and check this skill before finishing any reply to a question about how to use Claude or a Claude… |
| `/algorithmic-art` | Creating algorithmic art using p5.js with seeded randomness and interactive parameter exploration. Use this… |
| `/brand-guidelines` | Applies Anthropic's official brand colors and typography to any sort of artifact that may benefit from… |
| `/canvas-design` | Create beautiful visual art in .png and .pdf documents using design philosophy. You should use this skill… |
| `/claude-api` | Reference for the Claude API / Anthropic SDK — model ids, pricing, params, streaming, tool use, MCP, agents… |
| `/discernment-nudge` | After you give a substantive answer or draft that the user may act on — advice or recommendations, drafted… |
| `/doc-coauthoring` | Guide users through a structured workflow for co-authoring documentation. Use when user wants to write… |
| `/docx` | Use this skill whenever the user wants to create, read, edit, or manipulate Word documents (.docx files) or… |
| `/frontend-design` | Guidance for distinctive, intentional visual design when building new UI or reshaping an existing one. Helps… |
| `/internal-comms` | A set of resources to help me write all kinds of internal communications, using the formats that my company… |
| `/mcp-builder` | Guide for creating high-quality MCP (Model Context Protocol) servers that enable LLMs to interact with… |
| `/pdf` | Use this skill whenever the user wants to do anything with PDF files. This includes reading or extracting… |
| `/pptx` | Use this skill any time a .pptx or .potx file is involved in any way — as input, output, or both. This… |
| `/skill-creator` | Create new skills, modify and improve existing skills, and measure skill performance. Use when users want to… |
| `/slack-gif-creator` | Knowledge and utilities for creating animated GIFs optimized for Slack. Provides constraints, validation… |
| `/theme-factory` | Toolkit for styling artifacts with a theme. These artifacts can be slides, docs, reportings, HTML landing… |
| `/web-artifacts-builder` | Suite of tools for creating elaborate, multi-component claude.ai HTML artifacts using modern frontend web… |
| `/webapp-testing` | Toolkit for interacting with and testing local web applications using Playwright. Supports verifying… |
| `/xlsx` | Use this skill any time a spreadsheet file is the primary input or output. This means any task where the… |

### openai/codex

Coding agent that runs in your terminal. [The version Fenvyr uses](https://github.com/openai/codex/tree/cfbdbdcc4a6308425c91e70d30fca332f1bdd530).

| Call | What it does |
|---|---|
| `/create-statusline` | Build and enable a custom MCP statusline for the Codex CLI. Use when someone wants a provider that displays… |
| `/imagegen` | Generate or edit raster images when the task benefits from AI-created bitmap visuals such as photos… |
| `/match-settings-to-the-task` | Adjust your own Codex settings to match the task. Use when the user asks for a settings change or their… |
| `/openai-docs` | API first-timers, Codex/Work Q&A. If the user already has an OpenAI API integration, skip this skill for API… |
| `/review-agent` | Perform a read-only, defect-first review of a specified code change and return every actionable finding. Use… |
| `/openai-codex:skill-creator` | Create or update a Codex skill with appropriately scoped instructions and any needed supporting resources. |
| `/skill-installer` | Install Codex skills into $CODEX_HOME/skills from a curated list or a GitHub repo path. Use when a user asks… |

### anthropics/claude-plugins-official

Official, Anthropic-managed directory of high quality Claude Code Plugins. [The version Fenvyr uses](https://github.com/anthropics/claude-plugins-official/tree/c9308d8f85c0dd11919e9c9620743e5246980241).

40 of its 58 skills can be called.

| Call | What it does |
|---|---|
| `/claude-plugins-official:access` | Manage Discord channel access — approve pairings, edit allowlists, set DM/group policy. Use when the user… |
| `/configure` | Set up the Discord channel — save the bot token and review access policy. Use when the user pastes a Discord… |
| `/climb` | Work out where a teammate, the champion, or a team is on the steps of AI adoption, and what to try next. Use… |
| `/faq` | Turn repeat questions into a pinned FAQ. Use when a champion keeps answering the same questions. |
| `/hackathon` | Plan a hackathon, either from a team's real backlog or as open-ended creative play with Claude Code. Use… |
| `/maturity` | Evaluate an organization's AI maturity on the steps of AI adoption and write a polished, shareable HTML… |
| `/office-hours` | Set up and run Claude Code office hours, including the calendar event when the champion's own calendar… |
| `/patterns` | Find patterns worth sharing from recent PRs and repo history, both repeats to fix and good practices worth… |
| `/routines` | Set up recurring champion routines as Claude Code scheduled tasks. Use when a champion wants work like a… |
| `/claude-automation-recommender` | Analyze a codebase and recommend Claude Code automations (hooks, subagents, skills, plugins, MCP servers)… |
| `/breakdown-diagnosis` | When a machine goes down, reads the sensor window before the failure, the asset's maintenance history… |
| `/breakdown-to-next-report` | Runs the chain from a machine going down to the diagnosis landing in tomorrow's production report: reads the… |
| `/custom-connector` | Gets the plugin talking to a manufacturing system that has no vendor MCP, working down a seven-tier access… |
| `/customer-inquiry-intake` | Reads a customer RFQ in whatever shape it arrived — a PDF drawing package, a 40-line spreadsheet, a portal… |
| `/daily-production-report` | Produces the morning production report: output against plan by line, cell and product; OEE with… |
| `/data-consolidate` | Joins the plant's scheduled exports and connector data into one working dataset — ERP items (NetSuite or… |
| `/design-space-explore` | Generates a batch of CAD variants directly in Autodesk Fusion by applying changed parameters to an… |
| `/inspection-to-capa` | Runs the quality chain end to end: writes the nonconformance against the requirement it violates, searches… |
| `/morning-plant-pulse` | Runs the overnight chain that has the morning production report waiting before anyone asks for it: joins… |
| `/ncr-writeup` | Writes the nonconformance report: what was found and measured, the specific requirement it violates cited to… |
| `/onboarding` | Sets the plugin up for one plant on first run. Asks which ERP, CAD, CMMS and document system the plant uses… |
| `/quote-build` | Produces the make-to-order quote from the intake form, comparable prior jobs and cost history, with every… |
| `/rfq-to-quote` | Runs the whole RFQ-to-quote chain end to end: reads the inquiry and its drawings, checks it against what the… |
| `/root-cause-capa` | Reads sensor history, inspection measurements, maintenance records and prior tickets onto one verified… |
| `/supplier-escape-to-alternate-source` | Runs the cross-area chain from a nonconformance traced to purchased material through to an alternate-source… |
| `/supplier-quote-request` | Builds the RFQ package that goes out to suppliers — drawing and specification at the verified current… |
| `/trade-study-report` | Turns a filled-in trade study matrix and its analysis results into a scored comparison and a decision memo… |
| `/claude-md-improver` | Audit and improve CLAUDE.md files in repositories. Use when user asks to check, audit, update, improve, or… |
| `/attack-surface-analysis` | Attack surface analysis: a long audit in three stages (default attack surface reduction, early reachability… |
| `/ci-review` | The scan that the plugin's GitHub Action runs. |
| `/claude-security` | Claude Security: scan the codebase (the whole repository or a scoped part of it), scan changes (this… |
| `/hosted` | Hosted Claude Security: list what it has open for this repository, show one of its findings from a link or… |
| `/install-cli` | Write the claude-security command to ~/.local/bin, to run a scan by name from your shell. |
| `/threat-model` | Claude Security plugin: create or update a repository's threat model, or check the findings of a report that… |
| `/cardputer-buddy` | Iterate on the Cardputer-Adv MicroPython app bundle (Claude Buddy, Snake, Hello) after the device is already… |
| `/m5-onboard` | End-to-end onboarding for a freshly-plugged-in M5Stack ESP32 device (Cardputer, Cardputer-Adv, Core, CoreS3… |
| `/example-command` | An example user-invoked skill that demonstrates frontmatter options and the skills//SKILL.md layout |
| `/example-skill` | This skill should be used when the user asks to "demonstrate skills", "show skill format", "create a skill… |
| `/claude-plugins-official:frontend-design` | Guidance for distinctive, intentional visual design when building new UI or reshaping an existing one. Helps… |
| `/writing-hookify-rules` | This skill should be used when the user asks to "create a hookify rule", "write a hook rule", "configure… |

### anthropics/financial-services

Audit a spreadsheet for formula accuracy, errors, and common mistakes. Scopes to a selected range, a single…. [The version Fenvyr uses](https://github.com/anthropics/financial-services/tree/18162e3e891fc005e5e44523e392e73a1a202da8).

40 of its 64 skills can be called.

| Call | What it does |
|---|---|
| `/audit-xls` | Audit a spreadsheet for formula accuracy, errors, and common mistakes. Scopes to a selected range, a single… |
| `/earnings-analysis` | Create professional equity research earnings update reports (8-12 pages, 3,000-5,000 words) analyzing… |
| `/earnings-preview` | Build pre-earnings analysis with estimate models, scenario frameworks, and key metrics to watch. Use before… |
| `/model-update` | Update financial models with new data — quarterly earnings, management guidance, macro changes, or revised… |
| `/morning-note` | Draft concise morning meeting notes summarizing overnight developments, trade ideas, and key events for… |
| `/xlsx-author` | Produce a .xlsx file on disk (headless) instead of driving a live Excel workbook — for managed-agent… |
| `/break-trace` | Root-cause a reconciliation break to its source transaction or posting — follow the audit trail from the… |
| `/gl-recon` | Reconcile general ledger to subledger for a trade date or period — match at the position or transaction… |
| `/kyc-doc-parse` | Parse an investor or client onboarding packet into structured KYC fields — identity, ownership, control… |
| `/kyc-rules` | Apply the firm's KYC/AML rules grid to a parsed onboarding record — assign a risk rating, list every rule… |
| `/competitive-analysis` | Framework for building competitive landscape decks — market positioning, competitor deep-dives, comparative… |
| `/comps-analysis` | Build institutional-grade comparable company analyses with operating metrics, valuation multiples, and… |
| `/idea-generation` | Systematic stock screening and investment idea sourcing. Combines quantitative screens, thematic research… |
| `/pptx-author` | Produce a .pptx file on disk (headless) instead of driving a live PowerPoint document — for managed-agent… |
| `/sector-overview` | Create comprehensive industry and sector landscape reports covering market dynamics, competitive… |
| `/client-report` | Generate professional client-facing performance reports with portfolio returns, allocation breakdowns, and… |
| `/client-review` | Prepare for client review meetings with portfolio performance summary, allocation analysis, talking points… |
| `/investment-proposal` | Create professional investment proposals for prospective clients. Covers the firm's approach, proposed… |
| `/3-statement-model` | Complete, populate and fill out 3-statement financial model templates (Income Statement, Balance Sheet, Cash… |
| `/dcf-model` | Real DCF (Discounted Cash Flow) model creation for equity valuation. Retrieves financial data from SEC… |
| `/lbo-model` | This skill should be used when completing LBO (Leveraged Buyout) model templates in Excel for private equity… |
| `/accrual-schedule` | Build the period-end accrual schedule — for each accrual, compute the entry, cite the support, and draft the… |
| `/roll-forward` | Build a roll-forward schedule for a balance-sheet account — beginning balance plus activity less reversals… |
| `/variance-commentary` | Write flux commentary for every P&L and balance-sheet line over threshold — current vs prior period and vs… |
| `/deck-refresh` | Updates a presentation with new numbers — quarterly refreshes, earnings updates, comp rolls, rebased market… |
| `/ib-check-deck` | Investment banking presentation quality checker. Reviews a pitch deck or client-ready presentation for (1)… |
| `/pitch-deck` | Populates investment banking pitch deck templates with data from source files. Use when: user provides a… |
| `/nav-tieout` | Tie an LP statement to the fund's NAV pack — recompute the LP's capital account from the NAV components and… |
| `/ic-memo` | Draft a structured investment committee memo for PE deal approval. Synthesizes due diligence findings… |
| `/portfolio-monitoring` | Track and analyze portfolio company performance against plan. Ingests monthly/quarterly financial packages… |
| `/returns-analysis` | Build quick IRR/MOIC sensitivity tables for PE deal evaluation. Models returns across entry multiple… |
| `/bond-futures-basis` | Analyze the bond futures basis by pricing futures, identifying the cheapest-to-deliver, and comparing with… |
| `/bond-relative-value` | Perform relative value analysis on bonds by combining pricing, yield curve context, credit spreads, and… |
| `/equity-research` | Generate comprehensive equity research snapshots combining analyst consensus estimates, company… |
| `/fixed-income-portfolio` | Review fixed income portfolios by pricing multiple bonds, retrieving reference data, analyzing cashflows… |
| `/fx-carry-trade` | Evaluate FX carry trade opportunities by combining spot rates, forward points, interest rate differentials… |
| `/macro-rates-monitor` | Build macroeconomic and rates dashboards combining macro indicators, yield curves, inflation breakevens, and… |
| `/option-vol-analysis` | Analyze option volatility by combining vol surface data, option pricing with Greeks, and historical price… |
| `/swap-curve-strategy` | Analyze the interest rate swap curve by pricing swaps at multiple tenors, overlaying government and… |
| `/earnings-preview-single` | Generate a concise 4-5 page equity research earnings preview for a single company. Analyzes the most recent… |

### anthropics/knowledge-work-plugins

Open source repository of plugins primarily intended for knowledge workers to use in Claude Cowork. [The version Fenvyr uses](https://github.com/anthropics/knowledge-work-plugins/tree/cda82fc853026cda5cfac488ea6d931cf5c89859).

40 of its 236 skills can be called.

| Call | What it does |
|---|---|
| `/instrument-data-to-allotrope` | Convert laboratory instrument output files (PDF, CSV, Excel, TXT) to Allotrope Simple Model (ASM) JSON… |
| `/nextflow-development` | Run nf-core bioinformatics pipelines (rnaseq, sarek, atacseq) on sequencing data. Use when analyzing… |
| `/scientific-problem-selection` | This skill should be used when scientists need help with research problem selection, project ideation… |
| `/scvi-tools` | Deep learning for single-cell analysis using scvi-tools. This skill should be used when users need (1) data… |
| `/single-cell-rna-qc` | Performs quality control on single-cell RNA-seq data (.h5ad or .h5 files) using scverse best practices with… |
| `/start` | Set up your bio-research environment and explore available tools. Use when first getting oriented with the… |
| `/cowork-plugin-customizer` | Customize a Claude Code plugin for a specific organization's tools and workflows. Use when: customize… |
| `/create-cowork-plugin` | Guide users through creating a new plugin from scratch in a cowork session. Use when users want to create a… |
| `/customer-escalation` | Package an escalation for engineering, product, or leadership with full context. Use when a bug needs… |
| `/customer-research` | Multi-source research on a customer question or topic with source attribution. Use when a customer asks… |
| `/draft-response` | Draft a professional customer-facing response tailored to the situation and relationship. Use when answering… |
| `/kb-article` | Draft a knowledge base article from a resolved issue or common question. Use when a ticket resolution is… |
| `/ticket-triage` | Triage and prioritize a support ticket or customer issue. Use when a new ticket comes in and needs… |
| `/analyze` | Answer data questions -- from quick lookups to full analyses. Use when looking up a single metric… |
| `/build-dashboard` | Build an interactive HTML dashboard with charts, filters, and tables. Use when creating an executive… |
| `/create-viz` | Create publication-quality visualizations with Python. Use when turning query results or a DataFrame into a… |
| `/data-context-extractor` | Generate or improve a company-specific data analysis skill by extracting tribal knowledge from analysts. |
| `/data-visualization` | Create effective data visualizations with Python (matplotlib, seaborn, plotly). Use when building charts… |
| `/explore-data` | Profile and explore a dataset to understand its shape, quality, and patterns. Use when encountering a new… |
| `/sql-queries` | Write correct, performant SQL across all major data warehouse dialects (Snowflake, BigQuery, Databricks… |
| `/statistical-analysis` | Apply statistical methods including descriptive stats, trend analysis, outlier detection, and hypothesis… |
| `/validate-data` | QA an analysis before sharing -- methodology, accuracy, and bias checks. Use when reviewing an analysis… |
| `/write-query` | Write optimized SQL for your dialect with best practices. Use when translating a natural-language data need… |
| `/accessibility-review` | Run a WCAG 2.1 AA accessibility audit on a design or page. Trigger with "audit accessibility", "check a11y"… |
| `/design-critique` | Get structured design feedback on usability, hierarchy, and consistency. Trigger with "review this design"… |
| `/design-handoff` | Generate developer handoff specs from a design. Use when a design is ready for engineering and needs a spec… |
| `/design-system` | Audit, document, or extend your design system. Use when checking for naming inconsistencies or hardcoded… |
| `/research-synthesis` | Synthesize user research into themes, insights, and recommendations. Use when you have interview… |
| `/user-research` | Plan, conduct, and synthesize user research. Trigger with "user research plan", "interview guide"… |
| `/ux-copy` | Write or review UX copy — microcopy, error messages, empty states, CTAs. Trigger with "write copy for"… |
| `/architecture` | Create or evaluate an architecture decision record (ADR). Use when choosing between technologies (e.g… |
| `/code-review` | Review code changes for security, performance, and correctness. Trigger with a PR URL or diff, "review this… |
| `/debug` | Structured debugging session — reproduce, isolate, diagnose, and fix. Trigger with an error message or stack… |
| `/deploy-checklist` | Pre-deployment verification checklist. Use when about to ship a release, deploying a change with database… |
| `/documentation` | Write and maintain technical documentation. Trigger with "write docs for", "document this", "create a… |
| `/incident-response` | Run an incident response workflow — triage, communicate, and write postmortem. Trigger with "we have an… |
| `/standup` | Generate a standup update from recent activity. Use when preparing for daily standup, summarizing… |
| `/system-design` | Design systems, services, and architectures. Trigger with "design a system for", "how should we architect"… |
| `/tech-debt` | Identify, categorize, and prioritize technical debt. Trigger with "tech debt", "technical debt audit", "what… |
| `/testing-strategy` | Design test strategies and test plans. Trigger with "how should we test", "test strategy for", "write tests… |

### openai/skills

Skills Catalog for Codex. [The version Fenvyr uses](https://github.com/openai/skills/tree/49f948faa9258a0c61caceaf225e179651397431).

40 of its 43 skills can be called.

| Call | What it does |
|---|---|
| `/aspnet-core` | Build, review, refactor, or architect ASP.NET Core web applications using current official guidance for .NET… |
| `/chatgpt-apps` | Build, scaffold, refactor, and troubleshoot ChatGPT Apps SDK applications that combine an MCP server and… |
| `/cli-creator` | Build a composable CLI for Codex from API docs, an OpenAPI spec, existing curl examples, an SDK, a web app… |
| `/cloudflare-deploy` | Deploy applications and infrastructure to Cloudflare using Workers, Pages, and related platform services… |
| `/define-goal` | Help the user define a concrete, measurable goal before starting work, especially when they ask to use the… |
| `/figma-code-connect-components` | Connects Figma design components to code components using Code Connect mapping tools. Use when user says… |
| `/figma-create-design-system-rules` | Generates custom design system rules for the user's codebase. Use when user says "create design system… |
| `/figma-create-new-file` | Create a new blank Figma file. Use when the user wants to create a new Figma design or FigJam file, or when… |
| `/figma-generate-design` | Use this skill alongside figma-use when the task involves translating an application page, view, or… |
| `/figma-generate-library` | Build or update a professional-grade design system in Figma from a codebase. Use when the user wants to… |
| `/figma-implement-design` | Translates Figma designs into production-ready application code with 1:1 visual fidelity. Use when… |
| `/figma-use` | **MANDATORY prerequisite** — you MUST invoke this skill BEFORE every `use_figma` tool call. NEVER call… |
| `/openai:figma` | Use the Figma MCP server to fetch design context, screenshots, variables, and assets from Figma, and to… |
| `/gh-address-comments` | Help address review/issue comments on the open GitHub PR for the current branch using gh CLI; verify gh auth… |
| `/gh-fix-ci` | Use when a user asks to debug or fix failing GitHub PR checks that run in GitHub Actions; use `gh` to… |
| `/hatch-pet` | Create, repair, validate, visually QA, and package Codex-compatible animated pets and pet spritesheets from… |
| `/jupyter-notebook` | Use when the user asks to create, scaffold, or edit Jupyter notebooks (`.ipynb`) for experiments… |
| `/linear` | Manage issues, projects & team workflows in Linear. Use when the user wants to read, create or updates… |
| `/migrate-to-codex` | Migrate supported instruction files, skills, agents, and MCP config into Codex project and global files. |
| `/netlify-deploy` | Deploy web projects to Netlify using the Netlify CLI (`npx netlify`). Use when the user asks to deploy… |
| `/notion-knowledge-capture` | Capture conversations and decisions into structured Notion pages; use when turning chats/notes into wiki… |
| `/notion-meeting-intelligence` | Prepare meeting materials with Notion context and Codex research; use when gathering context, drafting… |
| `/notion-research-documentation` | Research across Notion and synthesize into structured documentation; use when gathering info from multiple… |
| `/notion-spec-to-implementation` | Turn Notion specs into implementation plans, tasks, and progress tracking; use when implementing… |
| `/openai:openai-docs` | Use when the user asks how to build with OpenAI products or APIs, asks about Codex itself or choosing Codex… |
| `/openai:pdf` | Use when tasks involve reading, creating, or reviewing PDF files where rendering and layout matter; prefer… |
| `/playwright-interactive` | Persistent browser and Electron interaction through `js_repl` for fast iterative UI debugging. |
| `/playwright` | Use when the task requires automating a real browser from the terminal (navigation, form filling, snapshots… |
| `/render-deploy` | Deploy applications to Render by analyzing codebases, generating render.yaml Blueprints, and providing… |
| `/screenshot` | Use when the user explicitly asks for a desktop or system screenshot (full screen, specific app or window… |
| `/security-best-practices` | Perform language and framework specific security best-practice reviews and suggest improvements. Trigger… |
| `/security-ownership-map` | Analyze git repositories to build a security ownership topology (people-to-file), compute bus factor and… |
| `/security-threat-model` | Repository-grounded threat modeling that enumerates trust boundaries, assets, attacker capabilities, abuse… |
| `/sentry` | Use when the user asks to inspect Sentry issues or events, summarize recent production errors, or pull basic… |
| `/speech` | Use when the user asks for text-to-speech narration or voiceover, accessibility reads, audio prompts, or… |
| `/transcribe` | Transcribe audio files to text with optional diarization and known-speaker hints. Use when a user asks to… |
| `/vercel-deploy` | Deploy applications and websites to Vercel. Use when the user requests deployment actions like "deploy my… |
| `/winui-app` | Bootstrap, develop, and design modern WinUI 3 desktop applications with C# and the Windows App SDK using… |
| `/yeet` | Use only when the user explicitly asks to stage, commit, push, and open a GitHub pull request in one flow… |
| `/openai:imagegen` | Generate or edit raster images when the task benefits from AI-created bitmap visuals such as photos… |

### openai/plugins

OpenAI Plugins. [The version Fenvyr uses](https://github.com/openai/plugins/tree/e9ae26d8afef9899c8e7cf6b3d50b1755d337cf3).

40 of its 532 skills can be called.

| Call | What it does |
|---|---|
| `/adobe-batch-edit-photos` | Apply consistent photo adjustments across a set of images so they look like they were edited together. Use… |
| `/adobe-create-mockups` | Use when a user wants to see their logo, design, or sketch on a product or scene mockup — mugs, t-shirts… |
| `/adobe-create-social-variations` | Resize, crop, or export any image or video into platform-ready social media assets using Adobe Creative… |
| `/adobe-design-from-template` | Create any visual design using Adobe Express templates — flyers, posters, social media posts (Instagram… |
| `/adobe-edit-quick-cut` | Create a punchy sizzle reel from a video using Adobe Quick Cut. Use this skill whenever a user wants to cut… |
| `/adobe-retouch-portraits` | Bulk-retouch a folder of portrait photos using Adobe tools — designed for wedding photographers and event… |
| `/airtable-cli` | Lists bases, reads and writes records, manages tables and fields, filters and searches data in Airtable via… |
| `/airtable-filters` | Use this skill when the user wants to find, filter, or narrow down Airtable records by field values, even… |
| `/airtable-overview` | Explains what Airtable is and how data is structured — bases, tables, fields, records, views, automations… |
| `/boltz-check-status` | Boltz job status and result recovery. Use when listing jobs, checking progress, resuming downloads… |
| `/boltz-cli-setup` | Boltz CLI setup and auth. Use when installing, updating, verifying, or authenticating `boltz-api`, or fixing… |
| `/boltz-protein-design` | Design new protein binders with Boltz. Use when generating protein, peptide, antibody, nanobody, or custom… |
| `/boltz-protein-screen` | Screen existing protein binders with Boltz. Use when ranking a supplied protein, peptide, antibody… |
| `/boltz-small-molecule-adme` | Predict Tier-1 ADME/ADMET for small molecules with Boltz from bare SMILES — no target, no docking. Use when… |
| `/boltz-small-molecule-design` | Design new small-molecule binders with Boltz. Use when generating novel ligands or hits for a target without… |
| `/boltz-small-molecule-screen` | Screen existing small-molecule libraries with Boltz. Use when docking, scoring, or ranking a supplied SMILES… |
| `/boltz-structure-and-binding` | Predict structures and binding for one defined complex with Boltz. Use when folding a protein, RNA, DNA, or… |
| `/ios-app-intents` | Design App Intents, app entities, and App Shortcuts for iOS system surfaces. Use when exposing app actions… |
| `/ios-debugger-agent` | Build, run, and debug iOS apps on Simulator with XcodeBuildMCP. Use when launching an app, inspecting… |
| `/ios-ettrace-performance` | Capture and interpret iOS Simulator ETTrace profiles. Use when profiling launch or runtime latency… |
| `/ios-memgraph-leaks` | Capture and inspect iOS leaks and memgraphs. Use when debugging leaked objects, retain cycles, memory… |
| `/ios-simulator-browser` | Mirror an iOS Simulator into the Codex in-app browser and render SwiftUI previews from importable Swift… |
| `/swiftui-liquid-glass` | Implement and review iOS 26+ SwiftUI Liquid Glass UI. Use when adopting Liquid Glass or checking its… |
| `/swiftui-performance-audit` | Audit SwiftUI runtime performance from code first. Use when diagnosing slow rendering, janky scrolling… |
| `/swiftui-ui-patterns` | Build and refactor SwiftUI UI with component patterns and examples. Use when shaping navigation, state… |
| `/swiftui-view-refactor` | Refactor SwiftUI view files into stable, testable structure. Use when splitting large views, tightening data… |
| `/appkit-interop` | Bridge macOS SwiftUI into AppKit narrowly. Use when implementing representables, reaching NSWindow or… |
| `/build-run-debug` | Build, run, and debug macOS apps with shell-first Xcode and Swift workflows. Use when launching apps or… |
| `/liquid-glass` | Implement and review macOS SwiftUI Liquid Glass UI. Use when adopting system glass, removing conflicting… |
| `/packaging-notarization` | Prepare macOS packaging and notarization workflows. Use when archiving apps, validating bundles, or… |
| `/signing-entitlements` | Inspect macOS signing, entitlements, and Gatekeeper issues. Use when diagnosing code signing, sandbox… |
| `/swiftpm-macos` | Build, run, and test SwiftPM macOS packages and executables. Use when the repo is package-first or has no… |
| `/swiftui-patterns` | Build macOS SwiftUI scenes and components with desktop patterns. Use when shaping windows, commands… |
| `/telemetry` | Add and verify lightweight macOS runtime telemetry. Use when wiring Logger events or inspecting logs for… |
| `/test-triage` | Triage macOS tests across Xcode and SwiftPM. Use when narrowing failures, explaining assertions or crashes… |
| `/view-refactor` | Refactor macOS SwiftUI views and scenes into stable structure. Use when splitting large views, tightening… |
| `/window-management` | Customize macOS SwiftUI windows and scene behavior. Use when tuning window chrome, drag regions, placement… |
| `/frontend-app-builder` | Use for new frontend applications, dashboards, games, creative websites, hero sections, and visually driven… |
| `/frontend-testing-debugging` | Use when testing, debugging, or making targeted improvements to rendered frontend apps through the Build Web… |
| `/react-best-practices` | React and Next.js performance optimization guidelines from Vercel Engineering. This skill should be used… |

### mattpocock/skills

Skills for Real Engineers. Straight from my .agents directory. [The version Fenvyr uses](https://github.com/mattpocock/skills/tree/558baad362af1352fb24c7998d758ba15ed8d581).

| Call | What it does |
|---|---|
| `/ask-matt` | Ask which skill or flow fits your situation. A router over the skills in this repo. |
| `/mattpocock:code-review` | Review the changes since a fixed point (commit, branch, tag, or merge-base) along two axes: Standards (does… |
| `/codebase-design` | Shared vocabulary for designing deep modules. Use when the user wants to design or improve a module's… |
| `/diagnosing-bugs` | Diagnosis loop for hard bugs and performance regressions. Use when the user says "diagnose"/"debug this", or… |
| `/domain-modeling` | Build and sharpen a project's domain model. Use when discussing codebase terminology, writing or editing a… |
| `/grill-with-docs` | A relentless interview to sharpen a plan or design, which also creates docs (ADR's and glossary) as we go. |
| `/implement-spec` | Implement the result of /to-spec and /to-tickets in code. |
| `/implement` | Implement a piece of work based on a spec or set of tickets. |
| `/improve-codebase-architecture` | Scan a codebase for deepening opportunities, present them as a visual HTML report, then grill through… |
| `/pr` | Use when writing a PR body. |
| `/prototype` | Build a throwaway prototype to answer a design question. Use when the user wants to sanity-check whether a… |
| `/research` | Investigate a question against high-trust primary sources and capture the findings as a Markdown file in the… |
| `/retro` | Conduct a retrospective on a coding session. |
| `/setup-matt-pocock-skills` | Configure this repo for the engineering skills: set up its issue tracker, triage label vocabulary, and… |
| `/tdd` | Test-driven development. Use when the user wants to build features or fix bugs test-first, mentions… |
| `/to-spec` | Turn the current conversation into a spec and publish it to the project issue tracker: no interview, just… |
| `/to-tickets` | Break a plan, spec, or the current conversation into a set of tracer-bullet tickets, each declaring its… |
| `/triage` | Move issues and external PRs through a state machine of triage roles, categorise, verify, grill if needed… |
| `/wayfinder` | Plan a huge chunk of work (more than one agent session can hold) as a shared map of decision tickets on your… |
| `/wizard` | Generate an interactive bash wizard that walks a human through steps only they can perform. Use when… |
| `/claude-handoff` | Hand the current conversation off to a fresh background agent that picks up the work immediately. |
| `/ea` | Your executive assistant: hand it anything, it remembers what it learns, and you never manage its context. |
| `/loop-me` | Grill me about specs for the workflows I want to build, within this workspace. |
| `/perfect-docs` | The target state for a library's documentation site: quick starts, Learn, Guides and Reference, one home per… |
| `/setup-ts-deep-modules` | Wire dependency-cruiser into a TypeScript repo so each package is a deep module, with implementation hidden… |
| `/software-factory` | Shared language for designing a software factory: the tasks it runs and the services it plugs into. |
| `/writing-beats` | Writing, exploit; assemble raw material into a journey of beats, grounding each term before a beat leans on… |
| `/writing-fragments` | Writing, explore: mine raw fragments, no structure yet. |
| `/writing-shape` | Writing, exploit: shape raw material into an article, paragraph by paragraph. |
| `/git-guardrails-claude-code` | Set up Claude Code hooks to block dangerous git commands (push, reset --hard, clean, branch -D, etc.) before… |
| `/migrate-to-shoehorn` | Migrate test files from `as` type assertions to @total-typescript/shoehorn. Use when user mentions shoehorn… |
| `/scaffold-exercises` | Create exercise directory structures with sections, problems, solutions, and explainers that pass linting… |
| `/grill-me` | A relentless interview to sharpen a plan or design. |
| `/grilling` | Grill the user relentlessly about a plan, decision, or idea. Use when the user wants to stress-test their… |
| `/handoff` | Compact the current conversation into a handoff document for another agent to pick up. |
| `/teach` | Teach the user a new skill or concept, within this workspace. |
| `/to-questionnaire` | Turn a decision you can't fully answer into a questionnaire for someone else to fill in. |
| `/wait-what` | Stop. That last message did not land: re-pitch it. |
| `/writing-for-agents` | Writing documents for agents. Use when creating or editing skills, or modifying AGENTS.md or CLAUDE.md. |

### obra/superpowers

An agentic skills framework & software development methodology that works. [The version Fenvyr uses](https://github.com/obra/superpowers/tree/522986dabe61efd8bee711a6ffe30df679cf6195).

| Call | What it does |
|---|---|
| `/brainstorming` | You MUST use this before any creative work - creating features, building components, adding functionality… |
| `/diagnosing-superpowers` | Use when a superpowers session went wrong and your human partner wants to know why — repeated work, ignored… |
| `/dispatching-parallel-agents` | Use when facing 2+ independent tasks that can be worked on without shared state or sequential dependencies |
| `/executing-plans` | Use when executing an implementation plan in the current session as the implementer yourself — your human… |
| `/finishing-a-development-branch` | Use when implementation is complete, all tests pass, and you need to decide how to integrate the work |
| `/receiving-code-review` | Use when receiving code review feedback, before implementing suggestions, especially if feedback seems… |
| `/requesting-code-review` | Use when completing tasks, implementing major features, or before merging to verify work meets requirements |
| `/subagent-driven-development` | Use when executing implementation plans with independent tasks in the current session |
| `/systematic-debugging` | Use when encountering any bug, test failure, or unexpected behavior, before proposing fixes |
| `/test-driven-development` | Use when implementing any feature or bugfix, before writing implementation code |
| `/using-git-worktrees` | Use when starting feature work that needs isolation from current workspace or before executing… |
| `/using-superpowers` | Use when starting any conversation - establishes how to find and use skills, requiring skill invocation… |
| `/verification-before-completion` | Use when about to claim work is complete, fixed, or passing, before committing or creating PRs - requires… |
| `/writing-plans` | Use when you have a spec or requirements for a multi-step task, before touching code |
| `/writing-skills` | Use when creating new skills, editing existing skills, or verifying skills work before deployment |

### affaan-m/ECC

The agent harness performance optimization system. Skills, instincts, memory, security, and research-first development for Claude Code, Codex…. [The version Fenvyr uses](https://github.com/affaan-m/ECC/tree/d2ea884e813acaef74362f09a53f4a5d6626ecdd).

40 of its 332 skills can be called.

| Call | What it does |
|---|---|
| `/accessibility` | Design, implement, and audit accessible UI to WCAG 2.2 Level AA across Web, iOS, and Android — semantic ARIA… |
| `/agent-architecture-audit` | Full-stack diagnostic for agent and LLM applications. Audits the 12-layer agent stack for wrapper… |
| `/agent-eval` | Head-to-head comparison of coding agents (Claude Code, Aider, Codex, etc.) on custom tasks with pass rate… |
| `/agent-harness-construction` | Design and optimize AI agent action spaces, tool definitions, and observation formatting for higher… |
| `/agent-introspection-debugging` | Structured self-debugging workflow for AI agent failures using capture, diagnosis, contained recovery, and… |
| `/agent-payment-x402` | Add x402 payment execution to AI agents with per-task budgets, spending controls, and non-custodial wallets… |
| `/agent-runtime-gateway-smoke-test` | Verify a local agent API, temporary gateway tunnel, and remote sandbox callback with a tool-free task, then… |
| `/agent-security-hardening` | Security hardening guidance for AI agent frameworks that process untrusted content, invoke tools, write… |
| `/agent-self-evaluation` | Use after completing any non-trivial task. The agent self-rates its output on 5 axes — accuracy… |
| `/agent-sort` | Build an evidence-backed ECC install plan for a specific repo by sorting skills, commands, rules, hooks, and… |
| `/agentic-engineering` | Operate as an agentic engineer using eval-first execution, decomposition, and cost-aware model routing. Use… |
| `/agentic-os` | Build persistent multi-agent operating systems on Claude Code. Covers kernel architecture, specialist… |
| `/ai-first-engineering` | Engineering operating model for teams where AI agents generate a large share of implementation output. Use… |
| `/ai-regression-testing` | Regression testing strategies for AI-assisted development. Sandbox-mode API testing without database… |
| `/android-clean-architecture` | Clean Architecture patterns for Android and Kotlin Multiplatform projects — module structure, dependency… |
| `/angular-developer` | Generates Angular code and provides architectural guidance. Trigger when creating projects, components, or… |
| `/api-connector-builder` | Build a new API connector or provider by matching the target repo's existing integration pattern exactly… |
| `/api-design` | REST API design patterns including resource naming, status codes, pagination, filtering, error responses… |
| `/architecture-decision-records` | Capture architectural decisions as numbered ADR markdown files in docs/adr/ with context, alternatives… |
| `/article-writing` | Write articles, guides, blog posts, tutorials, newsletter issues, and other long-form content in a… |
| `/audio-plugin-state-recall` | Use when building, changing or reviewing an audio plug-in (VST3, with JUCE, DPF or another kit) to make sure… |
| `/automation-audit-ops` | Evidence-first automation inventory and overlap audit workflow for ECC. Use when the user wants to know… |
| `/autonomous-agent-harness` | Transform Claude Code into a fully autonomous agent system with persistent memory, scheduled operations… |
| `/autonomous-loops` | Patterns and architectures for autonomous Claude Code loops — from simple sequential pipelines to RFC-driven… |
| `/backend-patterns` | Backend architecture patterns, API design, database optimization, and server-side best practices for… |
| `/benchmark-methodology` | Score a scoped competitor set into comparable profile cards: nine weighted dimensions (positioning, voice… |
| `/benchmark-optimization-loop` | Turn a user's improvement goal into a bounded benchmark-guided loop: define success and hard constraints… |
| `/bengali-nlp` | Bengali (Bangla) text processing patterns including Unicode normalization, script detection, tokenization… |
| `/blender-motion-state-inspection` | Inspects Blender characters, rigs, poses, animation retargeting, ground contact, facing direction, or… |
| `/blueprint` | Turn a one-line objective into a step-by-step construction plan for multi-session, multi-agent engineering… |
| `/brand-discovery` | Run a structured, resumable multi-session brand identity interview across 8 modules (purpose, positioning… |
| `/brand-voice` | Build a source-derived writing style profile from real posts, essays, launch notes, docs, or site copy, then… |
| `/brownfield-retrospective` | Run the ECC engineering process retroactively against an existing project slice. Audit current state… |
| `/browser-qa` | Run automated post-deploy UI verification with a browser automation MCP (claude-in-chrome, Playwright, or… |
| `/bun-runtime` | Bun as runtime, package manager, bundler, and test runner. When to choose Bun vs Node, migration notes, and… |
| `/canary-watch` | Monitors and verifies deployed URLs after releases by checking HTTP endpoints, SSE streams, static assets… |
| `/carrier-relationship-management` | Manage truckload, LTL, and intermodal carrier portfolios: sourcing and FMCSA vetting, freight rate and… |
| `/change-impact` | Perform evidence-backed impact analysis before changing code, data, interfaces, or governance documents… |
| `/cisco-ios-patterns` | Cisco IOS and IOS-XE review patterns for show commands, config hierarchy, wildcard masks, ACL placement… |
| `/ck` | Persistent per-project memory for Claude Code (Context Keeper) driven by deterministic Node.js /ck commands… |

### multica-ai/andrej-karpathy-skills

A single CLAUDE.md file to improve Claude Code behavior, derived from Andrej Karpathy's observations on LLM coding pitfalls. [The version Fenvyr uses](https://github.com/multica-ai/andrej-karpathy-skills/tree/2c606141936f1eeef17fa3043a72095b4765b9c2).

| Call | What it does |
|---|---|
| `/karpathy-guidelines` | Behavioral guidelines to reduce common LLM coding mistakes. Use when writing, reviewing, or refactoring code… |

### firecrawl/firecrawl

Firecrawl is the knowledge infrastructure to make your agents smarter. It connects your agents to the web, and to Alexandria, our library of…. [The version Fenvyr uses](https://github.com/firecrawl/firecrawl/tree/0597caabf5f14b254dbda78fa0e089fc93a4ff12).

| Call | What it does |
|---|---|
| `/firecrawl-build-interact` | Integrate Firecrawl `/interact` into product code for dynamic pages and browser actions after scraping. Use… |
| `/firecrawl-build-onboarding` | Get Firecrawl credentials and SDK setup into a project. Use when an application needs `FIRECRAWL_API_KEY`… |
| `/firecrawl-build-scrape` | Integrate Firecrawl `/scrape` into product code for single-page extraction. Use when an app already has a… |
| `/firecrawl-build-search` | Integrate Firecrawl `/search` into product code and agent workflows. Use when an app needs discovery before… |
| `/firecrawl-build` | Integrate Firecrawl into application code whenever a product, agent, or workflow needs web data inside the… |

### DietrichGebert/ponytail

Makes your AI agent think like the laziest senior dev in the room. The best code is the code you never wrote. [The version Fenvyr uses](https://github.com/DietrichGebert/ponytail/tree/c01848810e995f356b91dfcf5d1d24fa8c5dda67).

| Call | What it does |
|---|---|
| `/ponytail-audit` | Quality audit of a whole repo: bugs, security holes, what breaks under real load, risky code without tests… |
| `/ponytail-debt` | List every `shortcut:` comment (and older `ponytail:` ones) as a debt ledger. One-shot report, changes… |
| `/ponytail-gain` | Show ponytail's measured savings (code, cost, speed) from the benchmark. One-shot display. Use for… |
| `/ponytail-help` | Quick reference for ponytail levels, skills and commands. One-shot display. Use for /ponytail-help… |
| `/ponytail-review` | Quality review of a change: is the logic right, is it safe, does it hold under real load, is risky code… |
| `/ponytail-task-to-pr` | Turns a task into a GitHub PR, then reviews and fixes it until nothing is left: worktree, branch, code… |
| `/ponytail` | Lazy senior dev mode: the smallest change that fully solves the task, and a reply a busy human understands… |

### nextlevelbuilder/ui-ux-pro-max-skill

An AI skill that provides design intelligence for building professional UI/UX across multiple platforms. [The version Fenvyr uses](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill/tree/5e1febc244421e894ae354f2e8876978fda73977).

| Call | What it does |
|---|---|
| `/banner-design` | Design banners for social media, ads, website heroes, creative assets, and print. Multiple art direction… |
| `/brand` | Brand voice, visual identity, messaging frameworks, asset management, brand consistency. Activate for… |
| `/ui-ux-pro-max-skill:design-system` | Token architecture, component specifications, and slide generation. Three-layer tokens… |
| `/design` | Comprehensive design skill: brand identity, design tokens, UI styling, logo generation (55 styles, Gemini… |
| `/slides` | Create strategic HTML presentations with Chart.js, design tokens, responsive layouts, copywriting formulas… |
| `/ui-styling` | Create beautiful, accessible user interfaces with shadcn/ui components (built on Radix UI + Tailwind)… |
| `/ui-ux-pro-max` | UI/UX design intelligence for web, mobile, and desktop. This skill should be used when designing, building… |

### garrytan/gstack

Ship agent-written code you can trust: review, QA, a destructive-command guard and PRs that carry their own evidence, for Claude Code and other…. [The version Fenvyr uses](https://github.com/garrytan/gstack/tree/431bce39b86d215d3af38886e3ecd9f828141f7c).

40 of its 71 skills can be called.

| Call | What it does |
|---|---|
| `/gstack` | Picks the right gstack skill: planning, review, QA, shipping, docs, security or design. Use for: gstack… |
| `/autoplan` | One plan, one approval, before coding a feature: CEO, design, eng and DX in one pass, then one read by… |
| `/benchmark-models` | Cross-model benchmark for gstack skills. Use for: cross model benchmark, compare claude gpt gemini. (gstack) |
| `/gstack:browse` | Drive a real browser via Aside: open pages, click flows, take screenshots, check console. Use for: browse a… |
| `/build-check` | Use when coding: run every check CI runs on a pull request, here, until green. Use for: run the checks, make… |
| `/canary` | Post-deploy canary monitoring. Use for: monitor after deploy, canary check. (gstack) |
| `/captain` | Run a crew of coding agents (/crew): one Captain starts workers under a daily spending limit, and each… |
| `/careful` | Safety guardrails for destructive commands (not for general coding cautions). Use for: careful mode, warn… |
| `/ci-audit` | Audit GitHub Actions speed, critical path, runner spend, cache, concurrency, and VM defaults. Use for: ci… |
| `/codex` | OpenAI Codex CLI wrapper: three modes. Use for: codex review, second opinion, outside voice challenge… |
| `/complexity-killer` | Rank safe simplifications across CI, hooks, rules, and docs: cost, harm, safe cut, and rollback. Read-only… |
| `/context-restore` | Restore working context from /context-save. Use for: resume where i left off, restore context, where was i… |
| `/context-save` | Save working context. Use for: save progress, save state, save my work, context save. (gstack) |
| `/design-consultation` | Design consultation: researches your space, proposes a complete design system, and previews fonts and… |
| `/design-html` | Build a finished HTML page from a mockup, a plan or a description. Use for: build the design, code the… |
| `/design-motion` | Design motion: animate UI in code, or loop an approved design as MP4/GIF. Use for: animate this component… |
| `/design-shotgun` | Design shotgun: generate AI design variants, open a comparison board, get feedback, iterate. Use for… |
| `/design-taste` | Measure a URL or image into a taste specimen canvas with verified tokens and DESIGN.md. (gstack) |
| `/deslop-shared-libs` | Find duplicated utilities and deduplicate shared code in recent work (report-only). Use for: find code worth… |
| `/devex-review` | Follows a tool's docs as a newcomer in an empty folder and reports what breaks. Use for: live dx audit, test… |
| `/gstack:diagram` | Turn English or mermaid into a diagram triplet: source, editable .excalidraw file, and rendered SVG + PNG… |
| `/digital-twin` | Use when testing or verifying external APIs, webhooks, OAuth, billing, email, multi-service workers without… |
| `/document-generate` | Generate missing documentation from scratch for a feature, module, or entire project. Use for: write docs… |
| `/document-release` | Makes a project's docs true again after a change or a whole release: goes commit by commit, finds each… |
| `/eval-plan` | Run a private experiment within its approved budget, or check an eval before publishing numbers. Use for… |
| `/freeze` | Restrict file edits to a specific directory for the session. Use for: freeze edits to directory, lock… |
| `/gstack-upgrade` | Upgrade gstack to the latest version. Use for: upgrade gstack, update gstack version. (gstack) |
| `/guard` | Full safety mode: destructive command warnings + directory-scoped edits. Use for: full safety mode, guard… |
| `/health` | Code quality dashboard: runs the project's type, lint, test and dead-code checks, finds what they leave out… |
| `/ios-clean` | Remove the DebugBridge SPM package and all #if DEBUG wiring from an iOS app. Use for: clean the ios debug… |
| `/ios-design-guidelines` | Design or build iPhone and iPad screens to Apple's guidelines and patterns from shipping apps. (gstack) |
| `/ios-design-review` | Visual design audit for iOS apps on real hardware. Use for: review the ios design, audit the iphone app… |
| `/ios-fix` | Autonomous iOS bug fixer. Use for: fix this ios bug, patch the iphone app. (gstack) |
| `/ios-qa` | Live-device iOS QA for SwiftUI apps. Use for: ios qa, test the iphone app, test the ipad app. (gstack) |
| `/ios-sync` | Regenerate the iOS debug bridge against the latest upstream gstack templates. Use for: resync the ios debug… |
| `/land-and-deploy` | Merge a pull request once its checks pass, release it, and use what changed on the live site, now and ten… |
| `/landing-report` | Shows who has claimed which version number: open pull requests, your other checkouts and tags, what… |
| `/learn` | Manage project learnings. Use for: show learnings, learn my taste. (gstack) |
| `/make-pdf` | Read first before any PDF (skip ReportLab, WeasyPrint or fpdf): one command turns markdown into a PDF. Use… |
| `/merge-queue` | Rank pull requests by what can land and who can unblock the rest. (gstack) |

### Leonxlnx/taste-skill

Agent skills that give coding agents taste: art direction, reference images and a browser check instead of generic AI pages. [The version Fenvyr uses](https://github.com/Leonxlnx/taste-skill/tree/033b4aa63209158a6a8dd90c8a20bc2e782efbca).

| Call | What it does |
|---|---|
| `/taste-copywriting` | Write or edit website and interface copy in ordinary language. Use for landing pages, portfolios, product… |
| `/design-taste-frontend` | Design, build or critique distinctive websites, landing pages, product pages, portfolios and working web… |
| `/taste-brand-mark` | Construct a one-colour logo, wordmark, lockups and favicon for a client whose page has no existing identity. |
| `/taste-style-character` | Use with character directions in Taste Skill for original figures that teach an interaction or react to state. |
| `/taste-data-picture` | Make a page claim visible as a time trace, comparison, range, schedule or meter. Use it when the reader… |
| `/taste-illustrate` | Draw a product, its output or a game's world for a drawn page (a game, a mascot app, an illustrated brand)… |
| `/taste-image-direction` | Compose local photographs into an editorial sequence for a place, project or product. Use it when crop… |
| `/taste-style-index` | Use with index directions in Taste Skill for a portfolio, catalogue, publication or schedule. |
| `/taste-mascot` | Draw an original SVG brand character and a small family of poses when a landing page has a recurring role… |
| `/taste-style-objects` | Use with object directions in Taste Skill for a product, material sample or still life. |
| `/taste-style-operations` | Use with Taste Skill operations directions for scheduling, reconciliation, allocation, monitoring or review. |
| `/taste-style-photographic` | Frame photos or film for Taste Skill on phones and desktops. |
| `/taste-style-print` | Use with print directions in Taste Skill for posters, publications and invitations. |
| `/taste-style-signal` | Use with signal directions in Taste Skill for software marketing, sound and data examples. |
| `/taste-style-space` | Frame architecture, venues and routes in Taste Skill. |
| `/taste-style-type` | Use for type directions in Taste Skill and pages led by lettering. |
| `/taste-style-workspace` | Use with workspace directions in Taste Skill for editors, settings, dashboards and queues. |

### pbakaus/impeccable

The design vocabulary for your coding agent. Steer with polish and bolder, review with critique and audit, catch AI slop before it ships. [The version Fenvyr uses](https://github.com/pbakaus/impeccable/tree/b6ac55db8e4d880695f2a5f03dc39e9facf0e839).

| Call | What it does |
|---|---|
| `/impeccable` | Use when the user wants to design, redesign, shape, critique, audit, polish, simplify, harden, animate, or… |

### JuliusBrussee/caveman

why use many token when few token do trick. Skill + local proxy for coding agents: shorter answers, smaller tool output, every original recoverable. [The version Fenvyr uses](https://github.com/JuliusBrussee/caveman/tree/95227c7c981aa64e97c2398cb3d704e2612fe4b7).

| Call | What it does |
|---|---|
| `/cavecrew` | When to delegate to `cavecrew-investigator` (locate code), `cavecrew-builder` (1-2 file edit) or… |
| `/caveman-commit` | Write a Conventional Commits message compressed to intent only. Use for "write a commit", "commit message"… |
| `/caveman-compress` | Compress a memory file such as CLAUDE.md or a todo list into caveman format to save input tokens, keeping a… |
| `/caveman-discover` | Find and label every LLM workflow in the repository so Caveman Cloud groups spend by workflow instead of one… |
| `/caveman-evidence-review` | Read-only review of Caveman Cloud evidence: cost, Cave Score, workflows, traces, latency, errors, routing… |
| `/caveman-explore` | Read-only repository explorer for cold-start orientation, broad cross-file localization, or when a direct… |
| `/caveman-help` | Quick-reference card for the three caveman skills and their commands. Trigger: /caveman-help or "caveman… |
| `/caveman-learn` | Act on a Caveman learn report - review the ranked token sinks, apply cost-lowering fixes with per-edit… |
| `/caveman-manage` | Inspect Caveman Cloud's experiment lifecycle and block unsafe execution. Use when asked to start, approve… |
| `/caveman-optimize` | Turn a Caveman optimization observation into an operator-chosen candidate with a paired baseline evaluation… |
| `/caveman-review` | Compressed code review - one line per finding with location, problem and fix. Use for /caveman-review… |
| `/caveman-setup` | Wire a repository through the Caveman Cloud gateway so every LLM request is measured, with no behavior… |
| `/caveman-stats` | Show recorded output and cache-read token usage and mode attribution for the current Claude Code session, or… |
| `/caveman` | Terse caveman voice: answer first, fluff gone, every technical fact kept. Use for /caveman, "caveman mode"… |
| `/investigate-first` | Diagnose ambiguous failures before editing. Use for unknown causes, intermittent behavior, performance… |
| `/lean-build` | Build feature work with high overbuilding risk. Use for new behavior, product slices, or integrations where… |
| `/megacave` | Caveman in Classical Chinese: 文言文 register, far fewer characters, technical terms verbatim. Invoke only with… |
| `/migration` | Implement reversible compatibility-safe transitions. Use for schema, data, API, protocol, configuration, or… |
| `/safe-refactor` | Restructure code while preserving behavior. Use for extraction, consolidation, ownership moves, or cleanup… |
| `/surgical-patch` | Fix bugs and small behavior changes at the narrowest responsible layer. Use when regression proof, preserved… |
| `/ultracave` | Caveman at maximum compression: fragments, one word when one word is enough, each fact once. Invoke only… |
| `/verify-and-stop` | Prove existing work meets acceptance conditions without expanding scope. Use for validation-only tasks… |

### addyosmani/agent-skills

Production-grade engineering skills for AI coding agents. [The version Fenvyr uses](https://github.com/addyosmani/agent-skills/tree/abeb209c43eb9fff62ab078d48c16d8d11d6257c).

| Call | What it does |
|---|---|
| `/accessibility-engineering` | Audits existing interfaces for WCAG 2.2 AA conformance and remediates the violations found. Use when… |
| `/api-and-interface-design` | Guides stable API and interface design. Use when designing APIs, module boundaries, or any public interface… |
| `/browser-testing-with-devtools` | Tests in real browsers via Chrome DevTools MCP. Use when building or debugging anything that runs in a… |
| `/ci-cd-and-automation` | Automates CI/CD pipeline setup. Use when setting up or modifying build and deployment pipelines. Use when… |
| `/code-review-and-quality` | Conducts multi-axis code review. Use before merging any change. Use when reviewing code written by yourself… |
| `/code-simplification` | Simplifies code for clarity. Use when refactoring code for clarity without changing behavior. Use when code… |
| `/constraint-driven-development` | Establishes a project's quality bar as a written contract and stops agents quietly lowering it. Interviews… |
| `/context-engineering` | Optimizes agent context setup. Use when starting a new session, when agent output quality degrades, when… |
| `/debugging-and-error-recovery` | Guides systematic root-cause debugging. Use when tests fail, builds break, something that worked yesterday… |
| `/deprecation-and-migration` | Manages deprecation and migration. Use when removing old systems, APIs, or features. Use when migrating… |
| `/documentation-and-adrs` | Records decisions and documentation, and detects when documentation has drifted from the code it describes… |
| `/doubt-driven-development` | Subjects every non-trivial decision to a fresh-context adversarial review before it stands. Use when you… |
| `/frontend-ui-engineering` | Builds production-quality, accessible, responsive user-facing UIs. Use when building or modifying interfaces… |
| `/git-workflow-and-versioning` | Structures git workflow practices. Use when making any code change. Use when committing, branching… |
| `/idea-refine` | Refines raw ideas into sharp, actionable concepts through structured divergent and convergent thinking. Use… |
| `/incremental-implementation` | Delivers changes incrementally in thin, verifiable slices. Use when implementing any feature or change that… |
| `/interview-me` | Extracts what the user actually wants instead of what they think they should want. Achieves this through… |
| `/observability-and-instrumentation` | Instruments code so production behavior is visible and diagnosable. Use when adding logging, metrics… |
| `/performance-optimization` | Optimizes application performance across frontend, backend, queries, and databases. Use when performance… |
| `/planning-and-task-breakdown` | Breaks work into ordered tasks. Use when you have a spec or clear requirements and need to break work into… |
| `/security-and-hardening` | Hardens code against vulnerabilities. Use when auditing an input handler for vulnerabilities, when handling… |
| `/shipping-and-launch` | Prepares production launches. Use when preparing to deploy to production, or when asking what needs to be in… |
| `/source-driven-development` | Grounds every implementation decision in official documentation. Use when you want to verify an approach… |
| `/spec-driven-development` | Creates specs before coding. Use when starting a new project, feature, or significant change and no… |
| `/addyosmani:test-driven-development` | Drives development with tests using the red-green-refactor loop. Use when implementing any logic, fixing any… |
| `/using-agent-skills` | Discovers and invokes agent skills. Use when starting a session, or when you need to decide which skill or… |

### thedotmack/claude-mem

Persistent Context Across Sessions for Every Agent – Captures everything your agent does during sessions, compresses it with AI, and injects…. [The version Fenvyr uses](https://github.com/thedotmack/claude-mem/tree/790093ff8449a213253d6579cb4063cf0d5ddfbf).

40 of its 44 skills can be called.

| Call | What it does |
|---|---|
| `/agent-cost-report` | Believable agent cost report for any period, default the last 7 full days PT, not counting today. Measured… |
| `/claude-mem-install` | Use this when setting up claude-mem on Cursor: local or remote worker, local host-login observer or remote… |
| `/mem-search` | Use this when the user asks to search memory, "did we already solve this?", "how did we do X last time?", or… |
| `/host-observer` | Use this when fulfilling claude-mem observer jobs on Grok Bot: reply only skip_summary or one full… |
| `/mem-setup` | This skill should be used when the user asks to "set up claude-mem", "pair claude-mem", "connect cmem", "add… |
| `/top-of-mind` | Keep the user's standing rules and the tools for their jobs in top of mind, the short list cmem.ai checks on… |
| `/babysit` | Watch a pull request or review cycle until it is ready to merge. Use when asked to babysit, monitor, or keep… |
| `/backup-setup` | Set up, check, or restore local claude-mem database snapshots. Use when the user says "set up backups"… |
| `/build-and-release` | Fully automate building and releasing a coding task. |
| `/build` | Fully automate a coding task with make-plan, do, and babysit. |
| `/ccs-align` | Run the CCS Align seat's hourly breathing cycle — prove the local claude-mem worker is healthy, pull needle… |
| `/childhood` | Babysit a shipped release after merge, publication, or deployment. Verify published packages, production… |
| `/cloud-sync` | Set up or check claude-mem cloud sync with cmem.ai Pro. Use when the user says "set up cloud sync", "sync my… |
| `/codex-setup` | Verify Claude-Mem in Codex Desktop after installation or when the user asks whether this Codex checkout… |
| `/design-is` | Audit a design against Dieter Rams' ten "Good design is..." principles, then hand off a /make-plan prompt… |
| `/gbrain` | Bring the user's GBrain pages into Claude-Mem as observations, then search them with mem-search. Use when… |
| `/claude-mem:handoff` | Generate a HANDOFF.md that captures goal, current state, files touched, failed attempts, and next steps — so… |
| `/how-it-works` | Explain how claude-mem captures observations, when memory injection kicks in, and where data lives. Use when… |
| `/knowledge-agent` | Build and query AI-powered knowledge bases from claude-mem observations. Use when users want to create… |
| `/learn-codebase` | Prime a codebase by reading every source file in full. Use when starting work on a new or unfamiliar… |
| `/me` | Build and use the owner's long-term memory of what they like, how they like things done, and the life it… |
| `/mode-creator` | Interactively create, install, activate, and verify custom claude-mem modes, including domain-specific… |
| `/oh-my-issues` | Cluster a GitHub issue backlog by root cause into a small set of plan-master issues, redirect children with… |
| `/owner-goals` | Map what the owner wants from the prompts they typed themselves (prompts an agent wrote are left out), then… |
| `/pathfinder` | Map a codebase into feature-grouped flowcharts, identify duplicated concerns across features, and propose a… |
| `/release` | Fully automate a release with version-bump and childhood. |
| `/repo-index-trace` | Locate code, check blast radius (dependents and dependencies), read line-numbered snippets, and see current… |
| `/request-progress` | Group recent conversations into overall requests, review each one's progress from memory, sort each into one… |
| `/screenpipe` | Search screen and audio history recorded by Screenpipe and optionally save selected context into claude-mem… |
| `/set-mode` | Set the claude-mem observation mode for one project only, by writing its .claude-mem.json. Use when asked to… |
| `/smart-explore` | Token-optimized structural code search using tree-sitter AST parsing. Use instead of reading full files when… |
| `/claude-mem:standup` | Facilitate a read-only standup across git worktrees, branches, or PRs to compare changes and produce one… |
| `/timeline-report` | Generate a "Journey Into \[Project\]" narrative report analyzing a project's entire development history from… |
| `/version-bump` | Maintainer release workflow for the thedotmack/claude-mem repository only. Handles version increments across… |
| `/weekly-digests` | Generate a serial week-by-week narrative digest of a project's full claude-mem timeline. Splits the timeline… |
| `/what-the` | What the? Use when the user wants a plain-English breakdown of something technical — the who, what, where… |
| `/wowerpoint` | Turn one document into a kawaii NotebookLM slide deck. Use for "wowerpoint this", "make a deck about "… |
| `/memory` | Search and save Claude-Mem observations from a goose session. |
| `/claude-mem-core` | How the claude-mem core works, for agents developing in this repo. Use when changing capture, the observer… |
| `/community-sweep` | Land community pull requests as the contributor and answer community issues on thedotmack/claude-mem. Takes… |

### browser-use/browser-use

Stealth browser infrastructure for AI agents. [The version Fenvyr uses](https://github.com/browser-use/browser-use/tree/fb2d8d0d31b2ad1203c291c9f304a53e833d360f).

| Call | What it does |
|---|---|
| `/browser-use` | Direct browser control via CDP for web interaction: automation, scraping, testing, screenshots, and site/app… |
| `/browser-use:cloud` | Build on Browser Use Cloud, the hosted API and SDK (V4): stealth cloud browsers for Playwright or Puppeteer… |
| `/open-source` | Reference for writing Python code against the browser-use 1.0 open-source library (Agent, Browser, Tools… |
| `/qa` | QA-test a website or web app and return a 1-5 quality score (5 = flawless, 1 = broken) with evidence. Use… |
| `/remote-browser` | Controls an isolated Browser Use Cloud browser from a sandboxed machine with the current Browser Use CLI. |
| `/x402` | Set up Browser Use Cloud payments with x402 — pay per request from a crypto wallet (USDC on Base mainnet)… |

### heygen-com/hyperframes

Open-source AI video editor: edit your footage, create and remake any video with Claude Code, Codex or HyperFrames Studio app. Write HTML, render…. [The version Fenvyr uses](https://github.com/heygen-com/hyperframes/tree/6a79bff408d45124777de8d4080fbf08fc9d7f05).

| Call | What it does |
|---|---|
| `/hyperframes:figma` | Bring Figma into a HyperFrames video - rendered assets, brand tokens, components, storyboard frames as… |
| `/hyperframes-cli` | HyperFrames CLI - scaffold, check frames, edit timelines, preview, render, share and project history; read… |
| `/hyperframes-registry` | About 450 ready-made HyperFrames blocks and components installed as editable source - transitions, overlays… |
| `/hyperframes` | Read first to make, edit, animate or render any video with HyperFrames (HTML rendered to video), including… |
| `/media-use` | Get or make any media for a HyperFrames video - music, sound effects, images, icons, logos, voiceover… |
| `/remotion-to-hyperframes` | Bring existing video code or footage into HyperFrames and verify it frame by frame against the original -… |
| `/reverse-any-video` | Rebuild any video file as an editable HyperFrames project - motion graphics, talking heads, live action or… |
| `/slideshow` | Build a HyperFrames slideshow to present live - slides, fragment reveals, branching hotspots and presenter… |
| `/style-sampling` | Make a new episode in a proven video style - Collage Explainer, Finance Explainer, Animated Science… |
| `/canopy-part-title` | Leaves sweep through the frame and part to reveal the headline. HyperFrames block, 1920×1080, 12s, 11… |
| `/code-slice-hero` | A tiled headline surface flips cell by cell under a sweeping depth field to reveal the rear headline… |
| `/cuboid-carousel` | A chain of bevelled cuboids rides a travelling wave as a content carousel. HyperFrames block, 1920×1080… |
| `/frost-sequence-camera-orbit` | An orbiting camera follows an ice logo as it breaks apart, reforms into two text moments, and fades… |
| `/glass-shard-title` | Glass shards fly in through fog and tile themselves into the headline. HyperFrames block, 1920×1080, 12.16s… |
| `/orbit-card` | A single feature card orbits a dot sphere on approved Blender camera motion. HyperFrames block, 1920×1080… |
| `/wireframe-portal-title` | A wireframe portal bursts open, the title comes through, then its letters swap into a second phrase… |
| `/agent-wrapped` | Make a personal Wrapped video from local agent history, memories or supplied notes. Use for “make my… |
| `/captions-overlay` | Overlay doctrine for captions in HyperFrames videos — the caption MODEL (drop / rail / embed) and the rule… |
| `/changelog-video` | Turn a weekly changelog .md into a finished branded changelog video (square 1080, ~45-60s, Annie VO… |
| `/cut-the-curve` | The technique catalog: five velocity-matched SEAMS (zoom-through, INVERSE zoom-through, cut-the-curve… |
| `/motion-doctrine` | GATEWAY — load FIRST before composing any HyperFrames animation or video. The high-level motion law that… |
| `/oversized-cursor` | House-style oversized macOS cursor technique for HyperFrames launch videos. Load whenever a scene involves… |
| `/seam-craft` | Render-correctness doctrine for scene-to-scene seams in HyperFrames launch videos — the prerequisites that… |
| `/hyperframes-docs` | Find answers in the HyperFrames documentation (HTML rendered to video). Use to look up how a HyperFrames… |

### tt-a1i/archify

Turn any idea, plan, or codebase into an interactive diagram or one-page answer: 10 diagram types, Architecture Diagnosis, Story video and PR…. [The version Fenvyr uses](https://github.com/tt-a1i/archify/tree/faace4a9443c8550326b4b101224db7cfcfc6c0c).

| Call | What it does |
|---|---|
| `/archify-pr` | Explain git branch changes, diffs, GitHub pull requests and GitLab merge requests with architecture… |
| `/archify` | Use when visualizing requirements, Mermaid or code as architecture, workflow, sequence, data-flow… |
| `/archify-review` | Review Archify issues, PRs, or code through value, cost, and impact to support evidence-based maintenance… |
| `/archify-tuning` | Improve Archify diagram accuracy, visual quality and complete authoring speed with fewer repairs. Use for… |
| `/simplify-codebase` | Simplification audit or authorized codebase simplification whose stated objective is to remove accidental… |
| `/test-value` | Improve test value and feedback cost when auditing slow, flaky, redundant or brittle tests; choosing tests… |

### cloudflare/security-audit-skill

A coding-agent skill for multi-phase security audits with independently verified, machine-readable findings. [The version Fenvyr uses](https://github.com/cloudflare/security-audit-skill/tree/ff8913ca900023b4b50b7d0db54fb9c321d7d29f).

1 of its 2 skills can be called.

| Call | What it does |
|---|---|
| `/security-audit` | Security guidance and vulnerability review for codebases, APIs, services, CLI tools, libraries, and daemons… |

### mvanhorn/last30days-skill

The #1 agentic social search engine. AI agent skill that researches any topic across Reddit, X, YouTube, TikTok, HN, Polymarket & 15+ sources. [The version Fenvyr uses](https://github.com/mvanhorn/last30days-skill/tree/9b89f81a79a0669066d2fcb3345424435c377040).

| Call | What it does |
|---|---|
| `/last30days` | Research the last 30 days; doctor diagnoses broken sources. |

### hugohe3/ppt-master

AI turns documents or topics into real, native PowerPoint decks—with native shapes, transitions and animations, data-backed charts and tables on…. [The version Fenvyr uses](https://github.com/hugohe3/ppt-master/tree/bc11507339013e56e03f54183d7e5ec76b2af276).

| Call | What it does |
|---|---|
| `/ppt-master` | AI-driven presentation workflow for generating editable PPTX decks and slides, reconstructing page visuals… |

### blader/humanizer

Agent skill that removes signs of AI-generated writing from text. [The version Fenvyr uses](https://github.com/blader/humanizer/tree/4440bf266fc1958ed52729e830c0c9139f6dbfc3).

| Call | What it does |
|---|---|
| `/humanizer` | Rewrite AI-sounding text so it reads like the writer without changing what it says. Use when editing or… |

### cathrynlavery/diagram-design

Editorial diagram design for Claude Code, Codex, GitHub Copilot, Cursor, Factory Droid, Qoder, and Pi. 54 diagram types. Self-contained HTML + SVG…. [The version Fenvyr uses](https://github.com/cathrynlavery/diagram-design/tree/d11bed3ec1e1da14d7c35999b493090a4f28f69a).

| Call | What it does |
|---|---|
| `/diagram-design` | Create branded architecture, architecture delta, IT current-state, flowchart, sequence, state machine… |
| `/security-report-validation` | Validate a suspected Diagram Design security finding before reporting or patching it. |

### ComposioHQ/awesome-claude-skills

A curated list of awesome Claude Skills, resources, and tools for customizing Claude AI workflows. [The version Fenvyr uses](https://github.com/ComposioHQ/awesome-claude-skills/tree/be2a406907dbc61b73e6827ded415c96139d13a2).

40 of its 864 skills can be called.

| Call | What it does |
|---|---|
| `/artifacts-builder` | Suite of tools for creating elaborate, multi-component claude.ai HTML artifacts using modern frontend web… |
| `/awesome-claude-skills:brand-guidelines` | Applies Anthropic's official brand colors and typography to any sort of artifact that may benefit from… |
| `/awesome-claude-skills:canvas-design` | Create beautiful visual art in .png and .pdf documents using design philosophy. You should use this skill… |
| `/changelog-generator` | Automatically creates user-facing changelogs from git commits by analyzing commit history, categorizing… |
| `/competitive-ads-extractor` | Extracts and analyzes competitors' ads from ad libraries (Facebook, LinkedIn, etc.) to understand what… |
| `/connect-apps` | Connect Claude to external apps like Gmail, Slack, GitHub. Use this skill when the user wants to send… |
| `/awesome-claude-skills:connect` | Connect Claude to any app. Send emails, create issues, post messages, update databases - take real actions… |
| `/content-research-writer` | Assists in writing high-quality content by conducting research, adding citations, improving hooks, iterating… |
| `/developer-growth-analysis` | Analyzes your recent Claude Code chat history to identify coding patterns, development gaps, and areas for… |
| `/domain-name-brainstormer` | Generates creative domain name ideas for your project and checks availability across multiple TLDs (.com… |
| `/file-organizer` | Intelligently organizes your files and folders across your computer by understanding context, finding… |
| `/image-enhancer` | Improves the quality of images, especially screenshots, by enhancing resolution, sharpness, and clarity… |
| `/awesome-claude-skills:internal-comms` | A set of resources to help me write all kinds of internal communications, using the formats that my company… |
| `/invoice-organizer` | Automatically organizes invoices and receipts for tax preparation by reading messy files, extracting key… |
| `/langsmith-fetch` | Debug LangChain and LangGraph agents by fetching execution traces from LangSmith Studio. Use when debugging… |
| `/lead-research-assistant` | Identifies high-quality leads for your product or service by analyzing your business, searching for target… |
| `/awesome-claude-skills:mcp-builder` | Guide for creating high-quality MCP (Model Context Protocol) servers that enable LLMs to interact with… |
| `/meeting-insights-analyzer` | Analyzes meeting transcripts and recordings to uncover behavioral patterns, communication insights, and… |
| `/raffle-winner-picker` | Picks random winners from lists, spreadsheets, or Google Sheets for giveaways, raffles, and contests… |
| `/awesome-claude-skills:skill-creator` | Guide for creating effective skills. This skill should be used when users want to create a new skill (or… |
| `/skill-share` | A skill that creates new Claude skills and automatically shares them on Slack using Rube for seamless team… |
| `/awesome-claude-skills:slack-gif-creator` | Toolkit for creating animated GIFs optimized for Slack, with validators for size constraints and composable… |
| `/tailored-resume-generator` | Analyzes job descriptions and generates tailored resumes that highlight relevant experience, skills, and… |
| `/template-skill` | Replace with description of the skill and when Claude should use it. |
| `/awesome-claude-skills:theme-factory` | Toolkit for styling artifacts with a theme. These artifacts can be slides, docs, reportings, HTML landing… |
| `/twitter-algorithm-optimizer` | Analyze and optimize tweets for maximum reach using Twitter's open-source algorithm insights. Rewrite and… |
| `/youtube-downloader` | Download YouTube videos with customizable quality and format options. Use this skill when the user asks to… |
| `/awesome-claude-skills:webapp-testing` | Toolkit for interacting with and testing local web applications using Playwright. Supports verifying… |
| `/21risk-automation` | Automate 21risk tasks via Rube MCP (Composio). Always search tools first for current schemas. |
| `/2chat-automation` | Automate 2chat tasks via Rube MCP (Composio). Always search tools first for current schemas. |
| `/ably-automation` | Automate Ably tasks via Rube MCP (Composio). Always search tools first for current schemas. |
| `/abstract-automation` | Automate Abstract tasks via Rube MCP (Composio). Always search tools first for current schemas. |
| `/abuselpdb-automation` | Automate Abuselpdb tasks via Rube MCP (Composio). Always search tools first for current schemas. |
| `/abyssale-automation` | Automate Abyssale tasks via Rube MCP (Composio). Always search tools first for current schemas. |
| `/accelo-automation` | Automate Accelo tasks via Rube MCP (Composio). Always search tools first for current schemas. |
| `/accredible-certificates-automation` | Automate Accredible Certificates tasks via Rube MCP (Composio). Always search tools first for current schemas. |
| `/acculynx-automation` | Automate Acculynx tasks via Rube MCP (Composio). Always search tools first for current schemas. |
| `/active-campaign-automation` | Automate ActiveCampaign tasks via Rube MCP (Composio). Always search tools first for current schemas. |
| `/addresszen-automation` | Automate Addresszen tasks via Rube MCP (Composio). Always search tools first for current schemas. |
| `/adobe-automation` | Automate Adobe tasks via Rube MCP (Composio). Always search tools first for current schemas. |

### Fission-AI/OpenSpec

Spec-driven development (SDD) for AI coding assistants. [The version Fenvyr uses](https://github.com/Fission-AI/OpenSpec/tree/44db134422e9a8e730e00a5c789a6b7d23a57027).

| Call | What it does |
|---|---|
| `/openspec-apply-change` | Implement tasks from an OpenSpec change. Use when the user wants to start implementing, continue… |
| `/openspec-archive-change` | Archive a completed OpenSpec change. Use when the user wants to finalize and archive a change after… |
| `/openspec-bulk-archive-change` | Archive multiple completed OpenSpec changes at once. Use when archiving several parallel changes. Also use… |
| `/openspec-continue-change` | Continue working on an OpenSpec change by creating the next artifact. Use when the user wants to progress… |
| `/openspec-explore` | Enter OpenSpec explore mode - a thinking partner for exploring ideas, investigating problems, and clarifying… |
| `/openspec-ff-change` | Fast-forward through OpenSpec artifact creation. Use when the user wants to quickly create all artifacts… |
| `/openspec-new-change` | Start a new OpenSpec change using the experimental artifact workflow. Use when the user wants to create a… |
| `/openspec-onboard` | Guided onboarding for OpenSpec - walk through a complete workflow cycle with narration and real codebase… |
| `/openspec-propose` | Propose a new OpenSpec change with all artifacts generated in one step. Use when the user wants to quickly… |
| `/openspec-sync-specs` | Sync delta specs from an OpenSpec change to main specs. Use when the user wants to update main specs with… |
| `/openspec-update-change` | Update an OpenSpec change by revising its existing planning artifacts and keeping them coherent with one… |
| `/openspec-verify-change` | Verify implementation matches OpenSpec change artifacts. Use when the user wants to validate that… |
| `/openspec` | The starting point for anything OpenSpec. Use for any edit to openspec/config.yaml, even a single rule. Use… |
| `/draft-openspec-docs` | Collaborative page-drafting mode for the OpenSpec docs. Builds a scratch plan inside the target page… |
| `/release-openspec` | Use this skill when releasing OpenSpec: audit merged work and changeset coverage, decide whether a catch-up… |
| `/verify-openspec-docs` | Fact-checks OpenSpec user documentation with a fresh-context subagent that re-runs commands and checks… |
| `/write-openspec-docs` | Switches into OpenSpec docs-writing mode; loads the house style guide and drafts or revises pages in its… |

### shanraisshan/claude-code-best-practice

from vibe coding to agentic engineering - practice makes claude perfect. [The version Fenvyr uses](https://github.com/shanraisshan/claude-code-best-practice/tree/7e481724ddf2e0b3c0e2f028bbf96e5a08d77070).

| Call | What it does |
|---|---|
| `/agent-browser` | Browser automation CLI for AI agents. Use when the user needs to interact with websites, including… |
| `/time-skill` | Display the current time in Pakistan Standard Time (PKT, UTC+5). Use when the user asks for the current… |
| `/weather-fetcher` | Instructions for fetching current weather temperature data for Dubai, UAE from Open-Meteo API |
| `/weather-svg-creator` | Creates an SVG weather card showing the current temperature for Dubai. Writes the SVG to… |
| `/presentation-structure` | Knowledge about the presentation slide format, weight system, navigation, and section structure |
| `/presentation-styling` | Knowledge about CSS classes, component patterns, and syntax highlighting in the presentation |
| `/vibe-to-agentic-framework` | The conceptual framework behind the presentation — what "Vibe Coding to Agentic Engineering" means, why the… |
| `/time-fetcher` | Instructions for fetching current Dubai time via bash command |
| `/time-svg-creator` | Creates an SVG time card showing the current time for Dubai. Writes the SVG to… |

### thedaviddias/Front-End-Checklist

🗂 The essential checklist for modern web development, for humans and AI agents. [The version Fenvyr uses](https://github.com/thedaviddias/Front-End-Checklist/tree/4bab469fa87246679a299596e619e730a174e1f9).

40 of its 392 skills can be called.

| Call | What it does |
|---|---|
| `/frontendchecklist` | Review frontend code and live pages against the Front-End Checklist (380+ rules for accessibility… |
| `/404-page` | Use when reviewing templates, rendered HTML, or shared components related to Create a custom 404 error page… |
| `/about-page` | Use when auditing metadata, crawlability, structured data, or indexability related to Create a dedicated… |
| `/accessibility-testing` | Use when reviewing component libraries, page flows, or CI pipelines that need repeatable accessibility… |
| `/accessible-authentication` | Use when reviewing sign-in, sign-up, MFA, CAPTCHA, recovery, and re-auth flows. Evaluate the full… |
| `/accessible-notifications` | Use when reviewing templates, rendered HTML, or shared components related to Make notifications accessible… |
| `/accessible-tables` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Use semantic… |
| `/accessible-tooltips` | Use when reviewing templates, rendered HTML, or shared components related to Create accessible tooltips… |
| `/accesskeys` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Ensure… |
| `/accordion-accessibility` | Use when reviewing templates, rendered HTML, or shared components related to Make accordions keyboard… |
| `/affiliate-disclosure` | Use when auditing metadata, crawlability, structured data, or indexability related to Provide clear… |
| `/ai-content` | Use when auditing metadata, crawlability, structured data, or indexability related to Audit and refine… |
| `/all-noindex-pages` | Use when auditing metadata, crawlability, structured data, or indexability related to Audit all noindex… |
| `/alt-text` | Use when reviewing image assets, markup, and CDN or build transforms related to Provide meaningful alt text… |
| `/anchor-smooth-scroll` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Provide… |
| `/anchor-text` | Use when auditing metadata, crawlability, structured data, or indexability related to Use descriptive anchor… |
| `/animated-content` | Use when auditing slow page loads, heavy assets, or rendering delays related to Convert animated GIFs to… |
| `/animation-performance` | Use when reviewing stylesheets, component styles, and responsive behavior related to Use transform and… |
| `/aria-allowed-attr` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Use only… |
| `/aria-command-name` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Provide… |
| `/aria-deprecated-role` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Avoid using… |
| `/aria-dialog-name` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Ensure… |
| `/aria-hidden-body` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Do not use… |
| `/aria-hidden-focus` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Remove… |
| `/aria-input-field-name` | Use when applies to all `` (except type=hidden), ``, ``, and custom form widgets using role=textbox… |
| `/aria-labels` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Provide… |
| `/aria-live-regions` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Announce… |
| `/aria-meter-name` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Provide… |
| `/aria-progressbar-name` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Provide… |
| `/aria-required-attr` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Include… |
| `/aria-required-children` | Use when applies to custom ARIA widgets using composite roles: tablist, list, listbox, menu, menubar, tree… |
| `/aria-required-parent` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Ensure ARIA… |
| `/aria-roles` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Use valid… |
| `/aria-text` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Avoid… |
| `/aria-toggle-field-name` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Provide… |
| `/aria-tooltip-name` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Provide… |
| `/aria-treeitem-name` | Use when applies to custom tree widgets built with role='tree', role='treeitem', and role='group'. Common in… |
| `/aria-valid-attr-value` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Use valid… |
| `/aria-valid-attr` | Use when reviewing rendered HTML, interactive components, or design-system patterns related to Ensure ARIA… |
| `/article-links` | Use when auditing metadata, crawlability, structured data, or indexability related to Optimize article link… |

### Nutlope/hallmark

Anti-AI-slop design skill for Claude Code, Cursor, and Codex. [The version Fenvyr uses](https://github.com/Nutlope/hallmark/tree/04977e15f3dfd6ee4b74c887dac3eb52665d6c92).

| Call | What it does |
|---|---|
| `/hallmark` | Design skill for websites and new pages that look designed, not generated. Use when the user asks to build… |

### coreyhaines31/marketingskills

Marketing skills for Claude Code and AI agents. CRO, copywriting, SEO, analytics, and growth engineering. [The version Fenvyr uses](https://github.com/coreyhaines31/marketingskills/tree/47035bbd89c1b472dc54c011189d234d68e9c234).

40 of its 53 skills can be called.

| Call | What it does |
|---|---|
| `/ab-testing` | When the user wants to plan, run, or read A/B tests, or asks a judgement call on one: is the result real… |
| `/ad-creative` | When the user wants to write or judge ad creative, or asks which ad, hook, or angle to run or kill… |
| `/ads` | When the user wants to plan, run, or fix paid ads on Google, Meta, and LinkedIn, or asks a judgement call on… |
| `/ai-seo` | When the user wants to get cited and recommended in AI answers (ChatGPT, Perplexity, AI Overviews), or asks… |
| `/analytics` | When the user wants to set up or audit analytics, or asks whether a metric or number is calculated right… |
| `/aso` | When the user wants to audit or optimize an App Store or Google Play listing, or asks which title, keywords… |
| `/attribution` | When the user wants to work out which marketing drives revenue, or asks whether a channel is really working… |
| `/churn-prevention` | When the user wants to reduce churn, or asks why customers cancel, whether to offer a discount or pause… |
| `/co-marketing` | When the user wants co-marketing partners or joint campaigns, or asks whether a partner fits, a size… |
| `/cold-email` | When the user wants to write or run B2B cold outbound, or asks whether an opener, reason to reach out, or… |
| `/community-marketing` | When the user wants to build or grow an online community, or asks whether a community is worth it, where to… |
| `/competitor-profiling` | When the user wants to research competitors into dated profiles, or asks what a rival charges, claims, or is… |
| `/competitors` | When the user wants to create or audit comparison and alternative pages ('X vs Y', 'X alternative', 'best X… |
| `/content-strategy` | When the user wants to plan content, or asks which topic or piece to prioritize, what to write about, or why… |
| `/conversion-tracking` | When the user wants to set up, audit, or fix conversion tracking to Google Ads, Meta, GA4, LinkedIn, and… |
| `/copy-editing` | When the user wants to edit, tighten, proofread, or refresh existing copy, or asks whether to keep, cut, or… |
| `/copywriting` | When the user wants to write or rewrite page copy (homepage, landing, pricing, feature), or asks which… |
| `/cro` | When the user wants more conversions from a page or form, or asks why a page isn't converting, what to… |
| `/marketingskills:customer-research` | When the user wants to run or synthesize customer research, or asks what customer quotes, reviews, or… |
| `/directory-submissions` | When the user wants to list a product in startup, SaaS, AI, MCP, and review directories, or asks which… |
| `/emails` | When the user wants to create or improve automated email sequences, or asks what to send, when, or whether… |
| `/events` | When the user wants to plan, run, sponsor, or speak at events, or asks whether an event or booth is worth… |
| `/free-tools` | When the user wants to plan or build a free tool as marketing, or asks whether a tool idea is worth building… |
| `/marketingskills:image` | When the user wants to create, generate, edit, or optimize marketing images, or asks which approach to take… |
| `/influencer-marketing` | When the user wants creator, influencer, or ambassador partnerships, or asks which creators fit, what to… |
| `/launch` | When the user wants to plan a product or feature launch, or asks whether it's ready, when to announce, or… |
| `/lead-magnets` | When the user wants to plan or improve a lead magnet, or asks what to give away for emails or how much to… |
| `/link-building` | When the user wants backlinks and mentions that lift rankings and AI citations, or asks how to get sites to… |
| `/marketing-council` | When the user wants several expert takes on a marketing decision, or asks what a famous marketer would say… |
| `/marketing-ideas` | When the user wants marketing ideas or growth tactics for a software product, or asks what to try to get… |
| `/marketing-loops` | When the user wants a recurring marketing job an AI agent runs on a cadence or trigger, or asks what a… |
| `/marketing-plan` | When the user wants a full marketing or go-to-market plan for a client, an advised company, or their own… |
| `/marketing-psychology` | When the user wants to apply psychology to marketing, or asks why buyers behave or value things as they do… |
| `/offers` | When the user wants to design or improve the offer itself, or asks why it isn't selling or how to add… |
| `/marketingskills:onboarding` | When the user wants better onboarding and activation, or asks why new users don't stick or what the first… |
| `/paywalls` | When the user wants to create or improve in-app paywalls and upgrade moments, or asks when or how hard to… |
| `/popups` | When the user wants to create or improve popups, modals, slide-ins, sticky bars, and banners, or asks… |
| `/pricing` | When the user wants to set pricing and packaging, or asks what to charge, whether to raise prices, or how to… |
| `/product-marketing` | When the user wants to create or update the product marketing context doc (.agents/product-marketing.md), or… |
| `/programmatic-seo` | When the user wants SEO pages at scale from templates and data, or asks whether a page set will rank or look… |

### emilkowalski/skills

Skills for Designers and Engineers. [The version Fenvyr uses](https://github.com/emilkowalski/skills/tree/f5ea3bc7340940483154e298c5c30905bad43b94).

| Call | What it does |
|---|---|
| `/animate-expo` | Build animations in React Native and Expo, making the decisions in the order that determines whether they… |
| `/animation-vocabulary` | Reverse-lookup glossary that turns a vague description of a web animation or motion effect into its exact… |
| `/apple-design` | Apple's approach to interface design and fluid, physical motion, translated for the web. Use when building… |
| `/ask-emil` | Ask which skill or flow fits your situation. A router over the skills in this repo. |
| `/ask-sonner` | Guide to Sonner, the React toast library — install and wire up the Toaster, pick the right toast() call… |
| `/break-ui` | Try to break a piece of UI by feeding it worst-case data — long names, unbreakable emails, one-letter names… |
| `/choreograph` | Coordinate several elements that animate together — decide what moves, in what order, how much they overlap… |
| `/emil-design-eng` | Build and polish UI motion and the invisible details that make an interface feel great. Decides whether… |
| `/find-me-a-prompt` | Look at a project and find which prompts from aiforui.dev/prompts are worth running on it, then run the one… |
| `/fix-layout-shift` | Fix interfaces that move when they shouldn't, in one component or across a whole app — content that jumps… |
| `/gestures` | Build drag, swipe, and sheet interactions that track the finger 1:1 and stay interruptible. Use when… |
| `/improve-animations` | Review, audit, and fix motion that already exists, in a diff, a component, or a whole app. Use when asked to… |
| `/learn-taste` | Turn a session's design corrections into rules, with their why, in DESIGN.md, a project skill, or a lint… |
| `/mobile-native` | Make a web app feel native on a phone — the small CSS and meta-tag fixes that separate "a website in a… |
| `/pick-ui-library` | Pick the library for a frontend task from a curated list — primitives, toasts, drawers, command menus, OTP… |
| `/emilkowalski:prototype` | Build multiple genuinely different versions of a UI piece you describe, rendered behind a visual picker so… |
| `/ui-research` | Research a UI question before building — open the products, open-source components, and docs that solve it… |
| `/write-swift` | How to write modern Swift well — modeling with value types, Swift 6 data-race safety and approachable… |

### ayghri/i-have-adhd

A skill to stop your coding agent from burying the answer. ADHD-friendly output. [The version Fenvyr uses](https://github.com/ayghri/i-have-adhd/tree/658a9d0ff51e087300d864d8fa3569426337f997).

| Call | What it does |
|---|---|
| `/i-have-adhd` | Shape output for a reader with ADHD: lead with the next action, number multi-step work, restate state across… |

### upstash/context7

Context7 Platform -- Up-to-date docs for AI agents. [The version Fenvyr uses](https://github.com/upstash/context7/tree/b289978345e11765b8e84b1875c701c222ccfee3).

| Call | What it does |
|---|---|
| `/context7-cli` | Use the ctx7 CLI to fetch library documentation and configure Context7 MCP. Activate when the user mentions… |
| `/context7-mcp` | This skill should be used when the user asks about libraries, frameworks, API references, or needs code… |
| `/find-docs` | Retrieves up-to-date documentation, API references, and code examples for any developer technology. Use this… |
| `/context7-docs` | Fetch up-to-date documentation and code examples for any library, framework, SDK, CLI tool, or cloud… |

### ChromeDevTools/chrome-devtools-mcp

Chrome DevTools for coding agents. [The version Fenvyr uses](https://github.com/ChromeDevTools/chrome-devtools-mcp/tree/c8b74b6ef217e6471ead2cb8eeb490b365ad89ae).

| Call | What it does |
|---|---|
| `/a11y-debugging` | Uses Chrome DevTools MCP for accessibility (a11y) debugging and auditing based on web.dev guidelines. Use… |
| `/chrome-devtools-cli` | Use this skill to write shell scripts or run shell commands to automate tasks in the browser or otherwise… |
| `/chrome-devtools` | Uses Chrome DevTools via MCP for efficient debugging, troubleshooting and browser automation. Use when… |
| `/cookie-debugging` | Uses Chrome DevTools MCP for inspecting, debugging, and testing cookies, session state, authentication… |
| `/debug-optimize-lcp` | Guides debugging and optimizing Largest Contentful Paint (LCP) using Chrome DevTools MCP tools. Use this… |
| `/inspect-in-devtools` | Use this skill to connect to the Chrome DevTools UI for interactive debugging, UI/UX review, Q&A, showing… |
| `/memory-leak-debugging` | Diagnoses and resolves memory leaks in JavaScript/Node.js applications. Use when a user reports high memory… |
| `/troubleshooting` | Uses Chrome DevTools MCP and documentation to troubleshoot connection and target issues. Trigger this skill… |

### K-Dense-AI/scientific-agent-skills

Turn any AI agent into an AI Scientist. The #1 Agent Skills library for science, used by 250,000+ scientists worldwide. 177 ready-to-use validated…. [The version Fenvyr uses](https://github.com/K-Dense-AI/scientific-agent-skills/tree/cf1d86a151032053f89089b79f24642240b754cb).

40 of its 177 skills can be called.

| Call | What it does |
|---|---|
| `/13c-metabolic-flux` | Estimates intracellular metabolic fluxes from steady-state carbon-13 isotope-tracing measurements using… |
| `/adaptyv` | Uses the Adaptyv Bio Foundry API and Python SDK to design protein characterization experiments, estimate… |
| `/aeon` | This skill should be used for time series machine learning tasks including classification, regression… |
| `/alphagenome` | Looks up precomputed AlphaGenome Atlas effects for any GRCh38 single-nucleotide variant (AVI score with… |
| `/analytical-method-validation` | Plans, executes, and documents validation, verification, and transfer of analytical procedures under the… |
| `/anndata` | Handles annotated matrices in single-cell analysis, .h5ad and Zarr files, and integration with the scverse… |
| `/arbor` | Applies Arbor Hypothesis Tree Refinement to research artifacts with repeatable evaluators, including model… |
| `/arboreto` | Infers candidate gene regulatory networks from bulk or single-cell expression data using AertsLab Arboreto… |
| `/astropy` | Core Python library for astronomy and astrophysics workflows that need Astropy APIs, including… |
| `/autoskill` | Analyzes user-requested Screenpipe history windows to detect repeated research workflows, match existing… |
| `/benchling-integration` | Benchling Python SDK and REST API integration for registry entities, inventory, ELN entries, workflows… |
| `/bgpt-paper-search` | Searches BGPT scientific papers by topic or DOI and retrieves claim-level evidence extracted from full text… |
| `/bids` | Organizes, queries, validates, and converts Brain Imaging Data Structure (BIDS) datasets. Supports… |
| `/biopython` | Provides Biopython workflows for sequence manipulation, file parsing (FASTA/GenBank/PDB), phylogenetics, and… |
| `/bioservices` | Provides a Python interface to bioinformatics services including UniProt, KEGG, ChEMBL, Reactome, QuickGO… |
| `/bulk-rnaseq` | Prepares bulk RNA-seq FASTQ, Salmon, STAR or featureCounts output for gene-level differential expression… |
| `/cantera` | Runs Cantera homogeneous chemical reactors and evaluates ignition delay with mechanism provenance… |
| `/cellprofiler` | Runs reproducible CellProfiler microscopy pipelines for nuclear segmentation, cell counts, and per-object… |
| `/cellxgene-census` | Queries the CZ CELLxGENE Census programmatically for versioned public single-cell and spatial… |
| `/cirq` | Google quantum computing framework. Use when targeting Google Quantum AI hardware, designing noise-aware… |
| `/citation-management` | Comprehensive citation management for academic research. Search OpenAlex, PubMed, and Google Scholar for… |
| `/clinical-decision-support` | Prepares and validates research-only clinical decision-support evaluation, evidence-profile, cohort… |
| `/clinical-reports` | Creates safety-bounded draft structures and runs local deterministic checks for clinical case, diagnostic… |
| `/cobrapy` | Performs constraint-based metabolic modeling with COBRApy, including FBA, pFBA, FVA, gene knockouts, flux… |
| `/consciousness-council` | Structures a multi-perspective council exercise for decisions, research trade-offs, and creative challenges… |
| `/dask` | Scales pandas, NumPy, and custom Python research workflows beyond memory or across clusters with Dask… |
| `/database-lookup` | Queries documented public database APIs with explicit endpoints, filters, pagination, and provenance. Used… |
| `/datalad` | Retrieves, versions, and publishes scientific datasets with DataLad and git-annex, and captures… |
| `/datamol` | Pythonic wrapper around RDKit with simplified interface and sensible defaults. Preferred for standard drug… |
| `/deepchem` | Builds molecular property prediction and MoleculeNet workflows with DeepChem, including SMILES… |
| `/deepspot-m` | Generates transcriptome-wide virtual spatial transcriptomics from H&E histology with DeepSpot-M. Used for… |
| `/deeptools` | NGS analysis toolkit. BAM to bigWig conversion, QC (correlation, PCA, fingerprints), heatmaps/profiles (TSS… |
| `/depmap` | Retrieves and analyzes Cancer Dependency Map (DepMap) release data, including CRISPR Chronos gene effects… |
| `/dhdna-profiler` | Applies the DHDNA framework as an exploratory rubric for reasoning and writing patterns in supplied text… |
| `/diffdock` | Predicts protein-small-molecule binding poses with DiffDock and DiffDock-L from PDB or sequence plus… |
| `/dnanexus-integration` | Builds and operates reproducible genomics workloads on DNAnexus with the dx CLI, dxpy, apps/applets, native… |
| `/esm` | Uses the Biohub esm Python SDK for ESM3 protein generation, ESMC embeddings, and ESMFold2 all-atom folding… |
| `/etetoolkit` | Analyzes, manipulates, compares, annotates, and visualizes phylogenetic or other hierarchical trees with ETE… |
| `/exa-search` | Searches scientific and technical web content with Exa and extracts page or PDF text from URLs in batches… |
| `/experimental-design` | Designs experiments and studies BEFORE data is collected — choosing a design, randomizing, blocking, and… |

### Imbad0202/academic-research-skills

Academic Research Skills for Claude Code: research → write → review → revise → finalize. [The version Fenvyr uses](https://github.com/Imbad0202/academic-research-skills/tree/4c014508f0daeded76e7dc8d84c02b5c021a4c5e).

| Call | What it does |
|---|---|
| `/academic-paper-reviewer` | Multi-perspective academic paper review with dynamic reviewer personas. Runs a 5-seat, role-separated review… |
| `/academic-paper` | 12-agent academic writing pipeline. 11 modes… |
| `/academic-pipeline` | Orchestrator for the full academic research pipeline: research -> write -> integrity check -> review ->… |
| `/deep-research` | Universal deep research agent team. 13-agent pipeline for rigorous academic research on any topic. 8 modes… |
| `/sr-screener` | Protocol-driven study screening for systematic, scoping and rapid reviews. Turns a proposal or PROSPERO… |

### obsidianmd/obsidian-skills

Teach your agent to use Obsidian and open formats including Markdown, Bases, JSON Canvas. [The version Fenvyr uses](https://github.com/obsidianmd/obsidian-skills/tree/43d0e1faa2c671b07264cfd5e2406d6f5745eba5).

| Call | What it does |
|---|---|
| `/defuddle` | Extract clean Markdown from HTML pages with Defuddle CLI. |
| `/json-canvas` | Create and edit JSON Canvas files (.canvas) with nodes, edges, groups, and connections. Use when working… |
| `/knap` | Render Markdown from templates and structured data using Knap CLI. Use when the user asks to apply a Knap… |
| `/obsidian-bases` | Create and edit Obsidian Bases (.base files) with views, filters, formulas, and summaries. Use when working… |
| `/obsidian-cli` | Interact with Obsidian vaults using the Obsidian CLI to read, create, search, and manage notes, tasks… |
| `/obsidian-headless` | Sync and publish Obsidian vaults from the command line with Obsidian Headless (`ob`), without the desktop… |
| `/obsidian-markdown` | Create and edit Obsidian Flavored Markdown with wikilinks, embeds, callouts, properties, and other… |

### vercel-labs/skills

The open agent skills tool - npx skills. [The version Fenvyr uses](https://github.com/vercel-labs/skills/tree/d39719a60cc463f507bec94c362b15b2bdd08a4e).

| Call | What it does |
|---|---|
| `/find-skills` | Helps users discover and install agent skills. Use when the user asks to find or install a skill, or asks… |
| `/pr-labeling` | Classify a skills CLI pull request from its description and patch, while respecting existing labels. |
| `/vercel-labs:triage` | Identify focused, evidence-backed skills CLI bug fixes worth quuu's attention. |

### wshobson/agents

Marketplace of plugins, agents, skills, and commands for Claude Code, Codex, Cursor, OpenCode, Antigravity, GitHub Copilot, and Pi, written once in…. [The version Fenvyr uses](https://github.com/wshobson/agents/tree/6bd882757248cbe78282d8625b61fec169bf3045).

40 of its 186 skills can be called.

| Call | What it does |
|---|---|
| `/screen-reader-testing` | Test web applications with screen readers including VoiceOver, NVDA, and JAWS. Use when validating screen… |
| `/wcag-audit-patterns` | Conduct WCAG 2.2 accessibility audits with automated testing, manual verification, and remediation guidance… |
| `/multi-reviewer-patterns` | Coordinate parallel code reviews across multiple quality dimensions with finding deduplication, severity… |
| `/parallel-debugging` | Debug complex issues using competing hypotheses with parallel investigation, evidence collection, and root… |
| `/parallel-feature-development` | Coordinate parallel feature development with file ownership strategies, conflict avoidance rules, and… |
| `/task-coordination-strategies` | Decompose complex tasks, design dependency graphs, and coordinate multi-agent work with proper task… |
| `/team-communication-protocols` | Structured messaging protocols for agent team communication including message type selection, plan approval… |
| `/team-composition-patterns` | Design optimal agent team compositions with sizing heuristics, preset configurations, and agent type… |
| `/fastapi-templates` | Create production-ready FastAPI projects with async patterns, dependency injection, and comprehensive error… |
| `/avoid-ai-writing` | Audit and rewrite prose so it stops reading as machine-generated. Use this skill when asked to remove… |
| `/api-design-principles` | Master REST and GraphQL API design principles to build intuitive, scalable, and maintainable APIs that… |
| `/architecture-patterns` | Implement proven backend architecture patterns including Clean Architecture, Hexagonal Architecture, and… |
| `/cqrs-implementation` | Implement Command Query Responsibility Segregation for scalable architectures. Use when separating read and… |
| `/event-store-design` | Design and implement event stores for event-sourced systems. Use when building event sourcing… |
| `/microservices-patterns` | Design microservices architectures with service boundaries, event-driven communication, and resilience… |
| `/projection-patterns` | Build read models and projections from event streams. Use when implementing CQRS read sides, building… |
| `/saga-orchestration` | Implement saga patterns for distributed transactions and cross-aggregate workflows. Use this skill when… |
| `/temporal-python-testing` | Test Temporal workflows with pytest, time-skipping, and mocking strategies. Covers unit testing, integration… |
| `/workflow-orchestration-patterns` | Design durable workflows with Temporal for distributed systems. Covers workflow vs activity separation, saga… |
| `/before-you-build` | Pre-build product and feature risk review for founders, product managers, and AI-assisted builders. Use this… |
| `/block-no-verify-hook` | Configure a PreToolUse hook to prevent AI agents from skipping git pre-commit hooks with --no-verify and… |
| `/defi-protocol-templates` | Implement DeFi protocols with production-ready templates for staking, AMMs, governance, and flash loans. Use… |
| `/nft-standards` | Implement NFT standards (ERC-721, ERC-1155) with proper metadata handling, minting strategies, and… |
| `/solidity-security` | Master smart contract security best practices to prevent common vulnerabilities and implement secure… |
| `/web3-testing` | Test smart contracts comprehensively using Hardhat and Foundry with unit tests, integration tests, and… |
| `/data-storytelling` | Transform data into compelling narratives using visualization, context, and persuasive structure. Use when… |
| `/kpi-dashboard-design` | Design effective KPI dashboards with metrics selection, visualization best practices, and real-time… |
| `/deployment-pipeline-design` | Design multi-stage CI/CD pipelines with approval gates, security checks, and deployment orchestration. Use… |
| `/github-actions-templates` | Create production-ready GitHub Actions workflows for automated testing, building, and deploying… |
| `/gitlab-ci-patterns` | Build GitLab CI/CD pipelines with multi-stage workflows, caching, and distributed runners for scalable… |
| `/secrets-management` | Implement secure secrets management for CI/CD pipelines using Vault, AWS Secrets Manager, or native platform… |
| `/cost-optimization` | Optimize cloud costs across AWS, Azure, GCP, and OCI through resource rightsizing, tagging strategies… |
| `/hybrid-cloud-networking` | Configure secure, high-performance connectivity between on-premises infrastructure and cloud platforms using… |
| `/istio-traffic-management` | Configure Istio traffic management including routing, load balancing, circuit breakers, and canary… |
| `/linkerd-patterns` | Implement Linkerd service mesh patterns for lightweight, security-focused service mesh deployments. Use when… |
| `/mtls-configuration` | Configure mutual TLS (mTLS) for zero-trust service-to-service communication. Use when implementing… |
| `/multi-cloud-architecture` | Design multi-cloud architectures using a decision framework to select and integrate services across AWS… |
| `/service-mesh-observability` | Implement comprehensive observability for service meshes including distributed tracing, metrics, and… |
| `/terraform-module-library` | Build reusable Terraform modules for AWS, Azure, GCP, and OCI infrastructure following… |
| `/context-driven-development` | Creates and maintains project context artifacts (product.md, tech-stack.md, workflow.md, tracks.md) in a… |

### github/awesome-copilot

Community-contributed instructions, agents, skills, and configurations to help you make the most of GitHub Copilot. [The version Fenvyr uses](https://github.com/github/awesome-copilot/tree/a76e5d427864407dd014a49602153da65083da3e).

40 of its 506 skills can be called.

| Call | What it does |
|---|---|
| `/3d-printing` | Design 3D-printable parts and assemblies, and model them in FreeCAD, Blender, SketchUp, SOLIDWORKS, Autodesk… |
| `/acquire-codebase-knowledge` | Use this skill when the user explicitly asks to map, document, or onboard into an existing codebase. Trigger… |
| `/acreadiness-assess` | Run the AgentRC readiness assessment on the current repository and produce a static HTML dashboard at… |
| `/acreadiness-generate-instructions` | Generate tailored AI agent instruction files via AgentRC instructions command. Produces… |
| `/acreadiness-policy` | Help the user pick, write, or apply an AgentRC policy. Policies customise readiness scoring by disabling… |
| `/activity-log` | Append structured events to a local append-only JSONL activity log (~/.copilot/activity-log.jsonl). Use… |
| `/ad-campaign-analyzer` | Use this skill when the user shares ad campaign performance data and asks what to cut, scale, or test… |
| `/add-educational-comments` | Add educational comments to the file specified, or prompt asking for file to comment if one is not provided. |
| `/adobe-after-effects-integrations` | Build, package, install and debug components that run beside or inside Adobe After Effects, and choose… |
| `/adobe-after-effects-scripting` | Automate Adobe After Effects and write, edit, debug or review its scripts and expressions. Covers… |
| `/adobe-illustrator-integrations` | Build, debug, package, and document Adobe Illustrator integrations: CEP extension panels, C++ SDK plug-ins… |
| `/adobe-illustrator-scripting` | Write, debug, and optimize Adobe Illustrator automation scripts using ExtendScript (JavaScript/JSX). Use… |
| `/agent-architecture` | Design AI agent architectures through requirements discovery, or audit and diagnose architectural flaws in… |
| `/agent-governance` | Patterns and techniques for adding governance, safety, and trust controls to AI agent systems. Use this… |
| `/agent-owasp-compliance` | Check any AI agent codebase against the OWASP Agentic Security Initiative (ASI) Top 10 risks. Use this skill… |
| `/agent-skill-stack` | Find, evaluate, and assemble the smallest compatible set of AI Agent Skills for an end-to-end… |
| `/agent-supply-chain` | Verify supply chain integrity for AI agent plugins, tools, and dependencies. Use this skill when: -… |
| `/agentic-eval` | Patterns and techniques for evaluating and improving AI agent outputs. Use this skill when: - Implementing… |
| `/ai-prompt-engineering-safety-review` | Comprehensive AI prompt engineering safety review and improvement prompt. Analyzes prompts for safety, bias… |
| `/ai-ready` | Make any repo AI-ready — analyzes your codebase and generates AGENTS.md, copilot-instructions.md, CI… |
| `/anti-ui-slop` | Stop coding agents from shipping generic UI. Use UIZZE''s 800,000+ real web and iOS screens to build… |
| `/api-breaking-change-detector` | Cross-references C# Web API controllers/DTOs against their TypeScript/JavaScript consumers (React, Angular… |
| `/appinsights-instrumentation` | Instrument a webapp to send useful telemetry data to Azure App Insights |
| `/apple-appstore-reviewer` | Serves as a reviewer of the codebase with instructions on looking for Apple App Store optimizations or… |
| `/arch-linux-triage` | Triage and resolve Arch Linux issues with pacman, systemd, and rolling-release best practices. |
| `/architecture-blueprint-generator` | Comprehensive project architecture blueprint generator that analyzes codebases to create detailed… |
| `/arduino-azure-iot-edge-integration` | Design and implement Arduino integration with Azure IoT Hub and IoT Edge, including secure provisioning… |
| `/arize-ai-provider-integration` | Creates, reads, updates, and deletes Arize AI integrations that store LLM provider credentials used by… |
| `/arize-annotation` | Creates and manages annotation configs (categorical, continuous, freeform label schemas) and annotation… |
| `/arize-dataset` | Creates, manages, and queries Arize datasets and examples. Covers dataset CRUD, appending examples… |
| `/arize-evaluator` | Handles LLM-as-judge evaluation workflows on Arize including creating/updating evaluators, running… |
| `/arize-experiment` | Creates, runs, and analyzes Arize experiments for evaluating and comparing model performance. Covers… |
| `/arize-instrumentation` | Adds Arize AX tracing to an LLM application for the first time. Follows a two-phase agent-assisted flow to… |
| `/arize-link` | Generates deep links to the Arize UI for traces, spans, sessions, datasets, labeling queues, evaluators, and… |
| `/arize-prompt-optimization` | Optimizes, improves, and debugs LLM prompts using production trace data, evaluations, and annotations… |
| `/arize-trace` | Downloads, exports, and inspects existing Arize traces and spans to understand what an LLM app is doing or… |
| `/aspire` | Aspire skill covering the Aspire CLI, AppHost orchestration, service discovery, integrations, MCP server, VS… |
| `/aspnet-minimal-api-openapi` | Create ASP.NET Minimal API endpoints with proper OpenAPI documentation |
| `/audit-integrity` | Enforce output quality, evidence verification, and quality gates across security audits. Use this skill when… |
| `/automate-this` | Analyze a screen recording of a manual process and produce targeted, working automation scripts. Extracts… |

### alchaincyf/nuwa-skill

你想蒸馏的下一个员工，何必是同事。蒸馏任何人的思维方式——心智模型、决策启发式、表达DNA。Distill how anyone thinks. [The version Fenvyr uses](https://github.com/alchaincyf/nuwa-skill/tree/9ea3fb2512db53860639acce36ac04873073a720).

| Call | What it does |
|---|---|
| `/huashu-nuwa` | 女娲造人：输入人名/主题/甚至只是模糊需求，自动深度调研→思维框架提炼→生成可运行的人物Skill。 两种入口：(1)明确人名→直接蒸馏 (2)模糊需求→诊断推荐→再蒸馏。… |

### virgiliojr94/book-to-skill

Turn books and documents into structured, on-demand Agent Skills — ready to study, reference, and apply knowledge across AI agents. [The version Fenvyr uses](https://github.com/virgiliojr94/book-to-skill/tree/d67567a47b33e0ee4ccf74e9c718448626d51749).

| Call | What it does |
|---|---|
| `/book-to-skill` | Converts books and documents into structured agent skills from local files (PDF, EPUB, DOCX, HTML, Markdown… |

### AgriciDaniel/claude-seo

Universal SEO skill for Claude Code. 30 sub-skills + 20 sub-agents covering technical SEO, E-E-A-T, schema, GEO/AEO, agent readiness (Lighthouse…. [The version Fenvyr uses](https://github.com/AgriciDaniel/claude-seo/tree/16d479239eaa83f1e2da6a2c8ad088f673c7a280).

| Call | What it does |
|---|---|
| `/seo-agentic` | Audit and fix agent readiness: the Lighthouse Agentic Browsing fraction, accessibility tree for agents… |
| `/seo-audit` | Run a full-site SEO audit and return a scored, prioritized report. Use only for site-wide checks; use… |
| `/seo-backlinks` | Analyze a site's backlink profile, anchors, toxic signals, competitors, gaps, and disavow candidates. Use… |
| `/seo-bing` | Bing Webmaster Tools + IndexNow extension. Microsoft Copilot citations are fed by the Bing index; this skill… |
| `/seo-cluster` | Cluster keywords by SERP overlap and design hub-and-spoke content architecture with internal links. Use for… |
| `/seo-competitor-pages` | Generate SEO-optimized competitor comparison and alternatives pages. Covers "X vs Y" layouts, "alternatives… |
| `/seo-content-brief` | Generate competitive SEO content briefs with per-section word counts, competitor scoring, keyword placement… |
| `/seo-content` | Evaluate page content for usefulness, E-E-A-T, readability, thinness, and AI citation readiness, plus… |
| `/seo-dataforseo` | Live SEO data via DataForSEO MCP server: SERP analysis, keyword research (volume, difficulty, intent… |
| `/seo-drift` | SEO drift monitoring: capture baselines of SEO-critical elements, detect changes, and track regressions over… |
| `/seo-ecommerce` | Analyze ecommerce SEO across product pages, product schema, Shopping visibility, marketplace signals, and… |
| `/seo-flow` | FLOW framework integration: evidence-led SEO using the Find → Leverage → Optimize → Win loop. Surfaces… |
| `/seo-geo` | Audit and improve content for AI Overviews and answer engines, including citability, entity clarity, crawler… |
| `/seo-google` | Google SEO APIs: Search Console (Search Analytics, URL Inspection, Sitemaps), PageSpeed Insights v5, CrUX… |
| `/seo-hreflang` | Hreflang and international SEO audit, validation, and generation. Detects common mistakes, validates… |
| `/seo-image-gen` | AI image generation for SEO assets: OG/social preview images, blog hero images, schema images, product… |
| `/seo-images` | Image optimization analysis for SEO and performance. Checks alt text, file sizes, formats, responsive… |
| `/seo-local` | Audit local SEO, including Google Business Profile, NAP consistency, citations, reviews, local schema… |
| `/seo-maps` | Maps intelligence for local SEO: geo-grid rank tracking, GBP profile auditing via API, review intelligence… |
| `/seo-page` | Analyze one supplied URL across on-page, content, technical metadata, schema, images, and performance. Use… |
| `/seo-plan` | Strategic SEO planning for new or existing websites. Industry-specific templates, competitive analysis… |
| `/seo-posthog` | PostHog MCP extension. PostHog analytics as a GA4 alternative or complement. Organic traffic, landing pages… |
| `/seo-programmatic` | Programmatic SEO planning and analysis for pages generated at scale from data sources. Covers template… |
| `/seo-publish` | Last step for a blog article that already exists as a Markdown or MDX file: run this plugin's pre-publish… |
| `/seo-schema` | Detect, validate, or generate Schema.org JSON-LD for a supplied page or entity. Use only when structured… |
| `/seo-shopify` | Uncapped, sitemap-complete crawl of a Shopify storefront using the merchant's Crawler Access signature from… |
| `/seo-sitemap` | Analyze existing XML sitemaps or generate new ones with industry templates. Validates format, URLs, and… |
| `/seo-sxo` | Diagnose search-experience and intent mismatches using SERP page types, user stories, and persona scoring… |
| `/seo-technical` | Audit technical SEO across crawlability, indexability, security, URLs, mobile, Core Web Vitals, rendering… |
| `/claude-seo:seo` | Comprehensive SEO analysis for any website or business type. Full site audits, single-page analysis… |
| `/seo-firecrawl` | Full-site crawling, scraping, and site mapping via Firecrawl MCP. Use when user says "crawl site", "map… |
| `/seo-matomo` | Matomo Reporting API extension. Self-hosted or Matomo Cloud analytics as a GA4 alternative or complement… |
| `/seo-unlighthouse` | Multi-page Lighthouse audit via the MIT-licensed Unlighthouse CLI. Free-tier alternative to running… |

### vercel-labs/agent-skills

Vercel's official collection of agent skills. [The version Fenvyr uses](https://github.com/vercel-labs/agent-skills/tree/18e8440f8e9eebe072fe1617bf19af957e942a97).

| Call | What it does |
|---|---|
| `/vercel-composition-patterns` | React composition patterns that scale. Use when refactoring components with boolean prop proliferation… |
| `/deploy-to-vercel` | Deploy applications and websites to Vercel. Use when the user requests deployment actions like "deploy my… |
| `/vercel-react-best-practices` | React and Next.js performance optimization guidelines from Vercel Engineering. This skill should be used… |
| `/vercel-react-native-skills` | React Native and Expo best practices for building performant mobile apps. Use when building React Native… |
| `/vercel-react-view-transitions` | Guide for implementing smooth, native-feeling animations using React's View Transition API (`` component… |
| `/vercel-cli-with-tokens` | Deploy and manage projects on Vercel using token-based authentication. Use when working with Vercel CLI… |
| `/vercel-optimize` | Use for Vercel cost and performance optimization on deployed projects, especially Next.js, SvelteKit, Nuxt… |
| `/web-design-guidelines` | Review UI code for Web Interface Guidelines compliance. Use when asked to "review my UI", "check… |
| `/writing-guidelines` | Review docs/prose for Writing Guidelines compliance. Use when asked to "review my docs", "check writing… |

### heydamir/unslop

A Claude skill that turns vibecoded, AI-looking UI into a designed interface. [The version Fenvyr uses](https://github.com/heydamir/unslop/tree/86c7e48a902b3ebab404a79489efdf16ae068773).

| Call | What it does |
|---|---|
| `/unslop` | Turns vibecoded, AI-looking UI into a designed interface with its own character. Finds a direction from the… |

### zarazhangrui/frontend-slides

Create beautiful slides on the web using a coding agent's frontend skills. [The version Fenvyr uses](https://github.com/zarazhangrui/frontend-slides/tree/9906a34d640d2111f724544cbc50f7f130569ae1).

| Call | What it does |
|---|---|
| `/frontend-slides` | Create stunning, animation-rich HTML presentations from scratch or by converting PowerPoint files. Use when… |

### wheresryan22/anatomy

An agent skill for creating detailed, interactive isometric illustrations of real-world machines and complex systems. Generates polished SVGs with…. [The version Fenvyr uses](https://github.com/wheresryan22/anatomy/tree/1482e8469b0a9e0d8cc18ea2740a01423d29ae80).

| Call | What it does |
|---|---|
| `/anatomy` | Build crafted, highly detailed, interactive isometric SVG figures that explain a technical idea as a real… |

### googleworkspace/cli

Community CLI for Google Workspace APIs. [The version Fenvyr uses](https://github.com/googleworkspace/cli/tree/a03c82b813732736e64d62910fd98f48b01a40c7).

40 of its 95 skills can be called.

| Call | What it does |
|---|---|
| `/gws-admin-reports` | Google Workspace Admin SDK: Audit logs and usage reports. |
| `/gws-calendar-agenda` | Google Calendar: Show upcoming events across all calendars. |
| `/gws-calendar-insert` | Google Calendar: Create a new event. |
| `/gws-calendar` | Google Calendar: Manage calendars and events. |
| `/gws-chat-send` | Google Chat: Send a message to a space. |
| `/gws-chat` | Google Chat: Manage Chat spaces and messages. |
| `/gws-classroom` | Google Classroom: Manage classes, rosters, and coursework. |
| `/gws-docs-write` | Google Docs: Append text to a document. |
| `/gws-docs` | Read and write Google Docs. |
| `/gws-drive-upload` | Google Drive: Upload a file with automatic metadata. |
| `/gws-drive` | Google Drive: Manage files, folders, and shared drives. |
| `/gws-events-renew` | Google Workspace Events: Renew/reactivate Workspace Events subscriptions. |
| `/gws-events-subscribe` | Google Workspace Events: Subscribe to Workspace events and stream them as NDJSON. |
| `/gws-events` | Subscribe to Google Workspace events. |
| `/gws-forms` | Read and write Google Forms. |
| `/gws-gmail-forward` | Gmail: Forward a message to new recipients. |
| `/gws-gmail-read` | Gmail: Read a message and extract its body or headers. |
| `/gws-gmail-reply-all` | Gmail: Reply-all to a message (handles threading automatically). |
| `/gws-gmail-reply` | Gmail: Reply to a message (handles threading automatically). |
| `/gws-gmail-send` | Gmail: Send an email. |
| `/gws-gmail-triage` | Gmail: Show unread inbox summary (sender, subject, date). |
| `/gws-gmail-watch` | Gmail: Watch for new emails and stream them as NDJSON. |
| `/gws-gmail` | Gmail: Send, read, and manage email. |
| `/gws-keep` | Manage Google Keep notes. |
| `/gws-meet` | Manage Google Meet conferences. |
| `/gws-modelarmor-create-template` | Google Model Armor: Create a new Model Armor template. |
| `/gws-modelarmor-sanitize-prompt` | Google Model Armor: Sanitize a user prompt through a Model Armor template. |
| `/gws-modelarmor-sanitize-response` | Google Model Armor: Sanitize a model response through a Model Armor template. |
| `/gws-modelarmor` | Google Model Armor: Filter user-generated content for safety. |
| `/gws-people` | Google People: Manage contacts and profiles. |
| `/gws-script-push` | Google Apps Script: Upload local files to an Apps Script project. |
| `/gws-script` | Manage Google Apps Script projects. |
| `/gws-shared` | gws CLI: Shared patterns for authentication, global flags, and output formatting. |
| `/gws-sheets-append` | Google Sheets: Append a row to a spreadsheet. |
| `/gws-sheets-read` | Google Sheets: Read values from a spreadsheet. |
| `/gws-sheets` | Google Sheets: Read and write spreadsheets. |
| `/gws-slides` | Google Slides: Read and write presentations. |
| `/gws-tasks` | Google Tasks: Manage task lists and tasks. |
| `/gws-workflow-email-to-task` | Google Workflow: Convert a Gmail message into a Google Tasks entry. |
| `/gws-workflow-file-announce` | Google Workflow: Announce a Drive file in a Chat space. |

### alirezarezvani/claude-skills

410 Claude Code skills & agent skills & plugins (120+ Agents, custom commands, 410+ skills, customizable references, scripts)for Claude Code, Codex…. [The version Fenvyr uses](https://github.com/alirezarezvani/claude-skills/tree/7c0ac67af0f9f4043685519f9913c84b31fc658e).

40 of its 481 skills can be called.

| Call | What it does |
|---|---|
| `/loop-library` | Discover, find, compare, audit, repair, adapt, and design repeatable AI-agent loops with explicit triggers… |
| `/boost-asio-pro` | Use for any C++ networking code with Boost.Asio or standalone Asio (TCP/UDP, SSL, timers, strands… |
| `/figure-view` | Use when an agent produces or hands over a diagram, chart, screenshot or other image file: render HTML, SVG… |
| `/hivemind` | Use when delegating grunt work to free opencode workers instead of spending Claude tokens: one worker or a… |
| `/minimalist` | Write the least code: no over-engineering, fewer dependencies. Use whenever the user wants it simpler… |
| `/rds-pg14-audit` | Use when the user asks what Amazon RDS or Aurora PostgreSQL 14 will cost after standard support ends on 28… |
| `/readme-polish` | Use when an existing README must be upgraded, audited, or made scannable: polish/美化/升级/优化/打磨 README, add… |
| `/strict-api` | Use when the user says 'no hallucinations', 'verify APIs' or 'don't invent functions', or code depends on a… |
| `/monetize` | Use when someone asks how to earn more from their own experience: side income, side hustle, monetizing a… |
| `/swedish-mentor` | Use when someone learning Swedish wants a learning path or YouTube clips and podcasts matched to their CEFR… |
| `/deepread` | Use when the user asks to deeply read a book, article, PDF, or document set; extract claims and evidence… |
| `/agent-launcher-orchestrator` | Use when someone wants to build, launch, grade or schedule a Claude Managed Agent in their own Anthropic… |
| `/grade-iterate` | Use when a launched managed agent needs grading against a rubric and improving ('grade my agent', 'is it… |
| `/interview` | Use when someone has an agent idea to scope before launch ('help me scope an agent'). Interviews them about… |
| `/run-without-you` | Use when a graded managed agent should run on a schedule, on an event trigger or on demand ('run it every… |
| `/stage-launch` | Use when a managed-agent build sheet is ready to launch ('launch it', 'deploy the agent'). Generates and… |
| `/wrap-up` | Use when closing out a launched managed agent ('wrap up', 'what do I own now'). Inventories primitives with… |
| `/business-growth-skills` | Use when a growth request needs routing between customer-success-manager, sales-engineer… |
| `/contract-and-proposal-writer` | Use when drafting a freelance contract, proposal, SOW, NDA or MSA for US, EU, UK or DACH jurisdictions… |
| `/customer-success-manager` | Use when reviewing customer accounts for health, churn risk or expansion. Scores health with… |
| `/revenue-operations` | Check sales pipeline and forecasts: pipeline coverage, forecast accuracy, magic number, CAC payback. Use… |
| `/sales-engineer` | Use for pre-sales work: RFP coverage gaps, competitive feature matrices or planning and scoring a proof of… |
| `/support-ops` | Use for any customer support operations question - SLA attainment and breaches (first response, resolution… |
| `/business-operations-skills` | Route internal operations requests to the right BizOps skill: process, vendors, capacity, internal comms… |
| `/capacity-planner` | Size an ops or support team and plan headcount: Erlang C queue models, utilization risk, hiring order. Use… |
| `/alirezarezvani:internal-comms` | Use when announcing a reorg, tool rollout, policy change, leadership change, layoff or acquisition… |
| `/knowledge-ops` | Use when writing, checking or cleaning up SOPs and runbooks. Generates them with sop_generator.py, checks… |
| `/new-hire-onboarding` | Use when someone new is joining a team and the first day, first week or first 90 days need to go right: a… |
| `/process-mapper` | Use when documenting an end-to-end business process (procurement, onboarding, handoffs) and finding where… |
| `/procurement-optimizer` | Cut spend on software and suppliers: SaaS audit, category spend review, slow purchasing cycles, supplier… |
| `/vendor-management` | Use when scoring or auditing vendors: scorecards, SLA compliance and service credits, third-party risk tier… |
| `/agent-protocol` | Use when C-suite advisor agents need to call each other or run a multi-role meeting. Defines invocation… |
| `/arquiteto-de-empresa` | Use when a founder wants to document or design a whole company as version-controlled markdown (company as… |
| `/board-deck-builder` | Use when building a board deck, investor update or QBR from all C-suite perspectives. Structures the… |
| `/board-meeting` | Use for /c-level-agents:boardroom or a strategic question that needs a structured multi-executive… |
| `/c-level-skills` | Find which C-level advisor fits a question: 14 C-suite roles, board meetings, culture, M&A. Use whenever the… |
| `/ceo-advisor` | Advice for a CEO or founder on running the company: board and investor trouble, raise or cut, strategy bets… |
| `/cfo-advisor` | Startup finance: runway and burn, unit economics (LTV, CAC, payback), fundraising and dilution. Load… |
| `/change-management` | Use when rolling out a reorg, pivot, tool switch, leadership change or product kill. Plans it with ADKAR… |
| `/chief-ai-officer-advisor` | Use for AI strategy decisions: API vs fine-tune vs build, EU AI Act or US state risk classification, when… |

### phuryn/pm-skills

PM Skills Marketplace: 100+ agentic skills, commands, and plugins — from discovery to strategy, execution, launch, and growth. [The version Fenvyr uses](https://github.com/phuryn/pm-skills/tree/9af7bfd0bc47fdad43c2eaa7a43cd13918e7aaef).

40 of its 72 skills can be called.

| Call | What it does |
|---|---|
| `/pm-skills:code-review` | Moved to phuryn/product-engineering, where it is maintained in the ai-shipping plugin; this copy says where… |
| `/intended-vs-implemented` | Moved to phuryn/product-engineering, where it is maintained in the ai-shipping plugin; this copy says where… |
| `/shipping-artifacts` | Moved to phuryn/product-engineering, where it is maintained in the ai-shipping plugin; this copy says where… |
| `/ab-test-analysis` | Analyze A/B test results with statistical significance, sample size validation, confidence intervals, and… |
| `/cohort-analysis` | Perform cohort analysis on user engagement data — retention curves, feature adoption trends, and… |
| `/pm-skills:sql-queries` | Generate SQL queries from natural language descriptions. Supports BigQuery, PostgreSQL, MySQL, and other… |
| `/brainstorm-okrs` | Brainstorm team-level OKRs aligned with company objectives — qualitative objectives with measurable key… |
| `/create-prd` | Create a lean, decision-ready Product Requirements Document with an 8-section template: summary, contacts… |
| `/dummy-dataset` | Generate realistic dummy datasets for testing with customizable columns, constraints, and output formats… |
| `/job-stories` | Create job stories using the 'When \[situation\], I want to \[motivation\], so I can \[outcome\]' format with… |
| `/live-polls` | A poll or vote in a meeting, workshop or training: 'run a quick poll', dot-voting, a confidence vote, a word… |
| `/live-qa` | Running audience Q&A at an all-hands, AMA, webinar, launch, sprint review or talk, or turning a session's… |
| `/outcome-roadmap` | Transform an output-focused roadmap into an outcome-focused one that communicates strategic intent. Rewrites… |
| `/pre-mortem` | Run a pre-mortem risk analysis on a PRD or launch plan. Categorizes risks as Tigers (real problems), Paper… |
| `/prioritization-frameworks` | Reference guide to 9 prioritization frameworks with formulas, when-to-use guidance, and templates — RICE… |
| `/release-notes` | Generate user-facing release notes from tickets, PRDs, or changelogs. Creates clear, engaging summaries… |
| `/pm-skills:retro` | Facilitate a structured sprint retrospective — what went well, what didn't, and prioritized action items… |
| `/sprint-plan` | Plan a sprint with capacity estimation, story selection, dependency mapping, and risk identification. Use… |
| `/stakeholder-map` | Build a stakeholder map using a power/interest grid, identify communication strategies per quadrant, and… |
| `/strategy-red-team` | Red-team a PRD, roadmap, or strategy by attacking its load-bearing assumptions before reality does… |
| `/summarize-meeting` | Summarize a meeting transcript into structured notes with date, participants, topic, key decisions, summary… |
| `/test-scenarios` | Create comprehensive test scenarios from user stories with test objectives, starting conditions, user roles… |
| `/user-stories` | Create user stories following the 3 C's (Card, Conversation, Confirmation) and INVEST criteria with… |
| `/wwas` | Create product backlog items in Why-What-Acceptance format — independent, valuable, testable items with… |
| `/beachhead-segment` | Identify the first beachhead market segment for a product launch. Evaluates segments against burning pain… |
| `/competitive-battlecard` | Create sales-ready competitive battlecards comparing your product against a specific competitor —… |
| `/growth-loops` | Identify growth loops (flywheels) for sustainable traction. Evaluates 5 loop types: Viral, Usage… |
| `/gtm-motions` | Identify the best GTM motions and tools across 7 motion types: Inbound, Outbound, Paid Digital, Community… |
| `/gtm-strategy` | Create a go-to-market strategy covering marketing channels, messaging, success metrics, and launch timeline… |
| `/ideal-customer-profile` | Identify the Ideal Customer Profile (ICP) from research data with demographics, behaviors, JTBD, and needs… |
| `/competitor-analysis` | Analyze competitors with strengths, weaknesses, and differentiation opportunities. Identifies direct… |
| `/customer-journey-map` | Create an end-to-end customer journey map with stages, touchpoints, emotions, pain points, and… |
| `/market-segments` | Identify 3-5 potential customer segments with demographics, JTBD, and product fit analysis. Use when… |
| `/market-sizing` | Estimate market size using TAM, SAM, and SOM with top-down and bottom-up approaches. Use when sizing a… |
| `/sentiment-analysis` | Analyze user feedback data to identify segments with sentiment scores, JTBD, and product satisfaction… |
| `/survey-design` | Writing or reviewing a survey or questionnaire: customer feedback, NPS, CSAT, CES, pricing, market research… |
| `/user-personas` | Create refined user personas from research data — 3 personas with JTBD, pains, gains, and unexpected… |
| `/user-segmentation` | Segment users from feedback data based on behavior, JTBD, and needs. Identifies at least 3 distinct user… |
| `/pm-skills:marketing-ideas` | Generate 5 creative, cost-effective marketing ideas with channels, messaging, and engagement rationale. Use… |
| `/north-star-metric` | Define a North Star Metric and 3-5 supporting input metrics that form a metrics constellation. Classify the… |

### OthmanAdi/planning-with-files

Planning with Files (PWF) is a Markdown planning skill for AI coding agents. Resume work after a context reset, keep parallel tasks separate and…. [The version Fenvyr uses](https://github.com/OthmanAdi/planning-with-files/tree/9aad6a45c050258d7d90aee304f18338f073f45a).

| Call | What it does |
|---|---|
| `/secure-planning-with-files` | Explicit Linux file-based planning for multi-step tasks. Maintains bounded untrusted Markdown notes under a… |
| `/planning-with-files` | Persistent file-based planning for multi-step AI-agent work. Keeps task_plan.md, findings.md, and… |
| `/planning-with-files-ar` | تخطيط مستمر قائم على الملفات لعمل وكلاء الذكاء الاصطناعي متعدد الخطوات. يحتفظ بملفات task_plan.md و… |
| `/planning-with-files-de` | Persistente dateibasierte Planung für mehrstufige Arbeit mit KI-Agenten. Hält task_plan.md, findings.md und… |
| `/planning-with-files-es` | Planificación persistente basada en archivos para tareas multipaso de agentes de IA. Mantiene task_plan.md… |
| `/planning-with-files-zh` | 用于多步骤 AI 代理工作的持久化文件规划系统。将 task_plan.md、findings.md 和 progress.md… |
| `/planning-with-files-zht` | 用於多步驟 AI 代理工作的持久化檔案規劃。將 task_plan.md、findings.md 與 progress.md… |

### JimLiu/baoyu-skills

Analyzes article structure, identifies positions requiring visual aids, generates illustrations with Type ×…. [The version Fenvyr uses](https://github.com/JimLiu/baoyu-skills/tree/bf1ff076e25f8da4a339eb1c8cf03361fea5ea4c).

| Call | What it does |
|---|---|
| `/baoyu-article-illustrator` | Analyzes article structure, identifies positions requiring visual aids, generates illustrations with Type ×… |
| `/baoyu-comic` | Knowledge comic creator supporting multiple art styles and tones. Creates original educational comics with… |
| `/baoyu-compress-image` | Compresses images to WebP (default) or PNG with automatic tool selection. Use when user asks to "compress… |
| `/baoyu-cover-image` | Generates article cover images with 5 dimensions (type, palette, rendering, text, mood) combining 11 color… |
| `/baoyu-danger-gemini-web` | Generates images and text via reverse-engineered Gemini Web API. Supports text generation, image generation… |
| `/baoyu-danger-x-to-markdown` | Converts X (Twitter) tweets and articles to markdown with YAML front matter. Uses reverse-engineered API… |
| `/baoyu-diagram` | Create professional diagrams with configurable dark/light theme via CSS custom properties. Use this skill… |
| `/baoyu-electron-extract` | Extracts resources and JavaScript from any installed Electron app (`.asar` bundle), restoring original… |
| `/baoyu-format-markdown` | Formats plain text or markdown files with frontmatter, titles, summaries, headings, bold, lists, and code… |
| `/baoyu-image-gen` | AI image generation with OpenAI GPT Image 2.5, Azure OpenAI, Google, OpenRouter, DashScope, Z.AI GLM-Image… |
| `/baoyu-infographic` | Generate professional infographics with 21 layout types and 22 visual styles. Analyzes content, recommends… |
| `/baoyu-markdown-to-html` | Converts Markdown to styled HTML with WeChat-compatible themes. Supports code highlighting, math, Mermaid… |
| `/baoyu-podcast-summary` | Summarizes podcasts, interviews, panels, and other conversation transcripts into an objective, reader-first… |
| `/baoyu-post-to-wechat` | Posts content to WeChat Official Account (微信公众号) via API or Chrome CDP. Supports article posting (文章) with… |
| `/baoyu-post-to-weibo` | Posts content to Weibo (微博). Supports regular posts with text, images, and videos, and headline articles… |
| `/baoyu-post-to-x` | Posts content and articles to X (Twitter). Supports regular posts with images/videos and X Articles… |
| `/baoyu-slide-deck` | Generates professional slide deck images from content. Creates outlines with style instructions, then… |
| `/baoyu-translate` | This skill should be used when the user asks to "translate", "翻译", "精翻", "translate article", "translate to… |
| `/baoyu-url-to-markdown` | Fetch any URL and convert to markdown using baoyu-fetch CLI (Chrome CDP with site-specific adapters)… |
| `/baoyu-wechat-summary` | Summarizes WeChat group chat highlights into a structured digest using the local wx-cli binary… |
| `/baoyu-xhs-images` | Generates infographic image card series with 12 visual styles, 8 layouts, and 3 color palettes. Breaks… |
| `/baoyu-youtube-transcript` | Downloads YouTube video transcripts/subtitles and cover images by URL or video ID. Supports multiple… |
| `/release-skills` | Universal release workflow. Auto-detects version files and changelogs. Supports Node.js, Python, Rust… |

### google/elephant-goldfish-model

Open-source plugin for designing and reviewing software with agents. [The version Fenvyr uses](https://github.com/google/elephant-goldfish-model/tree/74cb79cc3eaf0a0061aaeede6444529af1acfde0).

| Call | What it does |
|---|---|
| `/egm-bootstrap` | Bootstrap directory README.md files across a repository subtree. |
| `/egm-brainstorm` | Interactive ideation and brainstorming skill for the Elephant & Goldfish Model (EGM). Helps turn half-baked… |
| `/egm-draft` | Drafts a design document section-by-section using the concepts brief from egm-brainstorm (or user notes)… |
| `/egm-drift-report` | Runs drift detection on all design documents to check for document and code consistency. Produces an… |
| `/egm-lite` | Executes a lightweight 5-step EGM (Elephant-Goldfish-Model) protocol for small, rapid iterations… |
| `/egm-resolve` | The Elephant resolution skill. Ingests flat deficiency reports from concurrent Goldfish reviewers, applies… |
| `/egm-review-loop` | Executes the Antagonistic-Review process from the Elephant-Goldfish Model (EGM) via an automated multi-agent… |
| `/egm-review` | Orchestrates the EGM Goldfish Review Protocol. Used as part of the EGM process to perform design document… |
| `/egm` | Start or resume EGM from the user's task, project context, and available tools. Use when the user asks to… |
| `/egm-in-chat` | Use for a lightweight, document-first EGM brainstorm, plan, or proposal review in ChatGPT on web or desktop… |

### google/skills

Agent Skills for Google products and technologies. [The version Fenvyr uses](https://github.com/google/skills/tree/6b178b3d204f26def0ba36df99090e288b3ed469).

40 of its 245 skills can be called.

| Call | What it does |
|---|---|
| `/data-manager-api-audience-ingestion` | Guides developers through managing (adding, removing, and clearing) audience members for Google products… |
| `/data-manager-api-event-ingestion` | Guides developers through implementing event and conversion ingestion to Google products using the Data… |
| `/data-manager-api-setup` | Guides developers through client library installation and authentication setup steps for the Data Manager… |
| `/data-manager-api-troubleshooting` | Diagnoses and fixes errors, warnings, and missing data for Data Manager API event and audience ingestion… |
| `/google-ads-api-account-diagnostics` | Diagnoses Google Ads account performance issues via the public Google Ads API (GAQL) and the Google Ads MCP… |
| `/google-ads-api-mcp-setup` | Guides developers through installing and configuring the official open-source Google Ads MCP Server (local… |
| `/google-ads-api-quickstart` | Guides developers through Google Ads API quickstart: credential setup, choosing from 6 client… |
| `/google-ads-ios-app-promotion-developer` | Routes and executes native iOS deep linking, URL routing, and Google Analytics for Firebase (GA4F)… |
| `/google-mobile-ads-android-migrate-to-next-gen` | Migrates Android applications from the old, legacy Google Mobile Ads (GMA) SDK… |
| `/google-mobile-ads-banner` | Provides instructions to implement, integrate, or configure Google Mobile Ads (GMA) banner ads in Android… |
| `/google-mobile-ads-get-started` | Provides instructions for integrating the Google Mobile Ads (GMA) SDK. Use this skill when the user wants to… |
| `/google-mobile-ads-interstitial` | Provides instructions for implementing, integrating, or configuring Google Mobile Ads (GMA) SDK interstitial… |
| `/google-mobile-ads-rewarded` | Provides instructions for implementing, integrating, or configuring Google Mobile Ads (GMA) SDK rewarded ads… |
| `/google-mobile-ads-validate` | Validates a project's Google Mobile Ads (GMA) SDK integration for iOS, Android, or Unity projects. Use when… |
| `/google-publisher-tag-migrate-to-setconfig` | Migrates web publisher JavaScript and TypeScript code from deprecated Google Publisher Tag (GPT) setter and… |
| `/ima-dai-sdk` | Integrates the Google Interactive Media Ads (IMA) Dynamic Ad Insertion (DAI) SDK into websites, web apps… |
| `/ima-sdk-client-side` | Supports Interactive Media Ads (IMA) SDK. Use this skill for client-side ad insertion when you are… |
| `/google-analytics-admin-api-basics` | Manages Google Analytics account and property settings, enables the Analytics Admin API via the Cloud CLI… |
| `/google-analytics-data-api-basics` | Manages Google Analytics reporting data, enables the Analytics Data API via the Cloud CLI, and creates… |
| `/agent-platform-access-audit` | Audits AI agent data access, blast radius, and blocked policy operations in Google Cloud by querying Cloud… |
| `/agent-platform-agent-registry` | Manages Google Cloud Agent Registry (agentregistry.googleapis.com) resources using gcloud CLI and Kubernetes… |
| `/agent-platform-alert-configuration` | Configures best-practice alerting policies for AI agents using OpenTelemetry (OTel) metrics, generating… |
| `/agent-platform-architecture` | Designs, engineers, and validates enterprise Gemini platform architectures. Use when designing multi-project… |
| `/agent-platform-autorater-customization` | Customizes an autorater (evaluation metric) for an AI agent so its grades match the user's own judgment… |
| `/agent-platform-deploy` | Deploy open models or custom weights from Model Garden to Agent Platform endpoints, check the status of an… |
| `/agent-platform-endpoint-management` | Manages Agent Platform serving endpoints. Use when you need to create, list, describe, update, or delete… |
| `/agent-platform-eval-flywheel` | Measures and improves the quality of AI models and agents on Google Cloud using the Eval Quality Flywheel… |
| `/agent-platform-inference` | Connects to and performs inference with Google Cloud Agent Platform GenAI models, including First-Party… |
| `/agent-platform-migrate-from-ai-studio` | Guides agents and users through migrating from Gemini API in Google AI Studio to Gemini Enterprise Agent… |
| `/agent-platform-model-registry` | Agent Platform Model Registry Management. Use when you need to upload, list, describe, update, or delete… |
| `/agent-platform-prompt-management` | Manages and orchestrates prompts in Agent Platform. Use when you need to create, list, retrieve, version, or… |
| `/agent-platform-rag-engine-management` | Manage and query Agent Platform RAG Engine Corpora and retrieve grounded contexts using the Google GenAI… |
| `/agent-platform-semantic-governance` | Provisions, inspects, and manages Semantic Governance (SGP) on Agent Gateway in Gemini Enterprise Agent… |
| `/agent-platform-skill-registry` | Interact with the Gemini Enterprise Agent Platform Skill Registry to create and search for available skills… |
| `/agent-platform-troubleshooting` | Troubleshoots Google Cloud Gemini Enterprise Agent Platform issues across Agent Gateway, Agent Connectivity… |
| `/agent-platform-tuning-management` | Manages GenAI tuning jobs in Agent Platform. Use this to list, get, or cancel ongoing model tuning jobs… |
| `/agent-platform-tuning` | Agent Platform Model Tuning. Use when you need to fine-tune open models or Gemini models using Agent… |
| `/alloydb-basics` | Manages clusters, instances, and backups for AlloyDB for PostgreSQL, and integrates with AlloyDB Model… |
| `/api-gateway-backend-security-and-rate-limiting` | Secures and rate limits backend services behind Google Cloud API Gateway across OpenAPI 2.0 and OpenAPI 3.x… |
| `/api-gateway-mcp-server` | Configures Google Cloud API Gateway to act as a remote Model Context Protocol (MCP) server (Public Preview)… |

### titanwings/distilly

Distilly — Distill how they think into reusable Skills for any Agent or Bot. Formerly Colleague Skill（原同事 Skill）. [The version Fenvyr uses](https://github.com/titanwings/distilly/tree/0afc45c29c360ba7bc8260f1bb0bf34e9155f4fa).

| Call | What it does |
|---|---|
| `/distilly` | Set up the owner profile so a personal agent knows who it works for (first-run setup, \"get to know me\")… |

### latent-spaces/brag

You built it. Now brag. Turn the project you just created into a short, shareable launch video with one command. [The version Fenvyr uses](https://github.com/latent-spaces/brag/tree/51a7c5adb8d8dbd766882b12aa35dd167dfa358f).

| Call | What it does |
|---|---|
| `/brag-slim` | Turn a project directory or a website URL into a short, shareable launch video with music, motion, and share… |
| `/brag` | Turn the current project website into a short, polished, shareable launch video using Hyperframes. Use when… |

### janestreet/agent_skills

Agent skills. [The version Fenvyr uses](https://github.com/janestreet/agent_skills/tree/45a7e47ad18b692e0df94df5619bc38b482f3d51).

| Call | What it does |
|---|---|
| `/socratic-tutor` | Structured Socratic tutoring when the user explicitly asks to be taught, quizzed, or drilled to mastery on a… |

### wanshuiyin/Auto-claude-code-research-in-sleep

ARIS ⚔️ (Auto-Research-In-Sleep) — Lightweight Markdown-only skills for autonomous ML research: cross-model review loops, idea discovery, and…. [The version Fenvyr uses](https://github.com/wanshuiyin/Auto-claude-code-research-in-sleep/tree/a8fa389fc7a5b92c9c65cb59401f3baa89ee60a0).

40 of its 85 skills can be called.

| Call | What it does |
|---|---|
| `/ablation-planner` | Use when main results pass result-to-claim (claim_supported=yes or partial) and ablation studies are needed… |
| `/alphaxiv` | Quick single-paper lookup via AlphaXiv LLM-optimized summaries with tiered source fallback. Use when user… |
| `/analyze-results` | Analyze ML experiment results, compute statistics, generate comparison tables and insights. Use when user… |
| `/arxiv` | Search, download, and summarize academic papers from arXiv. Use when user says "search arxiv", "download… |
| `/auto-paper-improvement-loop` | Autonomously improve a generated paper via GPT-6-Astra xhigh review → implement fixes → recompile, for 2… |
| `/auto-review-loop-llm` | Autonomous research review loop using any OpenAI-compatible LLM API. Configure via llm-chat MCP server or… |
| `/auto-review-loop` | Autonomous multi-round research review loop. In Copilot CLI it defaults to the native complementary… |
| `/citation-audit` | Zero-context verification that every bibliographic entry in the paper is real, correctly attributed, and… |
| `/citation-crosscheck` | Double-blind bibliographic cross-check: one agent extracts each cited entry verbatim from the local .bib, a… |
| `/claims-drafting` | Draft patent claims for an invention. Use when user says \"撰写权利要求\", \"draft claims\", \"写权利要求书\", \"claim… |
| `/comm-lit-review` | Communications-domain literature review with Claude-style knowledge-base-first retrieval. Use when the task… |
| `/deepxiv` | Search and progressively read open-access academic papers through DeepXiv. Use when the user wants layered… |
| `/dse-loop` | Autonomous design space exploration loop for computer architecture and EDA. Runs a program, analyzes… |
| `/embodiment-description` | Write detailed embodiment descriptions for patent specifications. Use when user says \"撰写实施例\", \"write… |
| `/auto-claude-code-research-in-sleep:exa-search` | AI-powered web search via Exa with content extraction. Use when user says "exa search", "web search with… |
| `/experiment-audit` | Audit experiment integrity before claiming results. Uses cross-model review (external reviewer backend) to… |
| `/experiment-bridge` | Workflow 1.5: Bridge between idea discovery and auto review. Reads EXPERIMENT_PLAN.md, implements experiment… |
| `/experiment-plan` | Turn a refined research proposal or method idea into a detailed, claim-driven experiment roadmap. Use after… |
| `/experiment-queue` | SSH job queue for multi-seed/multi-config ML experiments with OOM-aware retry, stale-screen cleanup, and… |
| `/feishu-notify` | Send notifications to Feishu/Lark. Internal utility used by other skills, or manually via /feishu-notify… |
| `/figure-description` | Process user-provided patent figures and generate formal drawing descriptions. Use when user says \"附图处理\"… |
| `/figure-spec` | Generate deterministic publication-quality architecture, workflow, and pipeline diagrams from structured… |
| `/firecrawl-search` | Web search and page scraping via Firecrawl, returning full-page markdown. Use when user says "firecrawl… |
| `/formula-derivation` | Structures and derives research formulas when the user wants to 推导公式, build a theory line, organize… |
| `/grant-proposal` | Draft a structured grant proposal from research ideas and literature. Supports KAKENHI (Japan), NSF (US)… |
| `/idea-creator` | Generate and rank research ideas given a broad direction. Use when user says "找idea", "brainstorm ideas"… |
| `/idea-discovery-robot` | Workflow 1 adaptation for robotics and embodied AI. Orchestrates robotics-aware literature survey, idea… |
| `/idea-discovery` | Workflow 1: Full idea discovery pipeline to go from a broad research direction to validated, pilot-tested… |
| `/integrity-forensics` | Run the Anti-Autoresearch integrity-forensics sweep (span-anchored evidence ledger → GPT auditors propose… |
| `/interview-cheatsheet` | Generate a long-form Chinese interview-prep cheat sheet on a specific ML/LLM topic — formulas with… |
| `/invention-structuring` | Structure a raw invention idea into a formal invention disclosure. Use when user says \"构建发明\", \"structure… |
| `/jurisdiction-format` | Compile patent application into jurisdiction-specific filing format. Use when user says \"格式转换\"… |
| `/keenable-search` | Keyless web search and page fetch via Keenable. Use when user says "keenable search", "web search without an… |
| `/kill-argument` | Two-thread adversarial review: a fresh reviewer constructs the strongest 200-word rejection memo, then a… |
| `/lean-formalize` | Develop and verify a mathematical proof in Lean, continue an incomplete Lean project, or audit whether it… |
| `/mermaid-diagram` | Generate Mermaid diagrams from user requirements. Supports flowcharts, sequence diagrams, class diagrams, ER… |
| `/meta-apply` | Privileged applier that LANDS meta-optimize / corpus-audit patches the user approved — the ONLY skill… |
| `/meta-optimize` | Analyze ARIS usage logs and propose optimizations to SKILL.md files, reviewer prompts, and workflow… |
| `/monitor-experiment` | Monitor running experiments, check progress, collect results. Use when user says "check results", "is it… |
| `/novelty-check` | Verify research idea novelty against recent literature. Use when user says "查新", "novelty check", "有没有人做过"… |

### greensock/gsap-skills

Official AI skills for GSAP. These skills teach AI coding agents how to correctly use GSAP (GreenSock Animation Platform), including best practices…. [The version Fenvyr uses](https://github.com/greensock/gsap-skills/tree/aed9cfd3277740755f6bfc1155c7aa645403b760).

| Call | What it does |
|---|---|
| `/gsap-core` | Official GSAP skill for the core API — gsap.to(), from(), fromTo(), easing, duration, stagger, defaults… |
| `/gsap-frameworks` | Official GSAP skill for Vue, Svelte, and other non-React frameworks — lifecycle, scoping selectors, cleanup… |
| `/gsap-performance` | Official GSAP skill for performance — prefer transforms, avoid layout thrashing, will-change, batching. Use… |
| `/gsap-plugins` | Official GSAP skill for GSAP plugins — registration, ScrollToPlugin, ScrollSmoother, Flip, Draggable… |
| `/gsap-react` | Official GSAP skill for React — useGSAP hook, refs, gsap.context(), cleanup. Use when the user wants… |
| `/gsap-scrolltrigger` | Official GSAP skill for ScrollTrigger — scroll-linked animations, pinning, scrub, triggers. Use when… |
| `/gsap-timeline` | Official GSAP skill for timelines — gsap.timeline(), position parameter, nesting, playback. Use when… |
| `/gsap-utils` | Official GSAP skill for gsap.utils — clamp, mapRange, normalize, interpolate, random, snap, toArray, wrap… |

### composio-community/awesome-codex-skills

A curated list of practical Codex skills for automating workflows across the Codex CLI and API. [The version Fenvyr uses](https://github.com/composio-community/awesome-codex-skills/tree/0930e1373789d2eda449039f7ac154b33031de89).

40 of its 880 skills can be called.

| Call | What it does |
|---|---|
| `/agent-deep-links` | Build, validate, and troubleshoot deep links for Codex, Cursor, VS Code, Visual Studio, and similar tools… |
| `/awesome-codex-skills:brand-guidelines` | Applies OpenAI's brand colors and typography to any artifact that should match the Codex/OpenAI… |
| `/awesome-codex-skills:canvas-design` | Create beautiful visual art in .png and .pdf documents using design philosophy. You should use this skill… |
| `/awesome-codex-skills:changelog-generator` | Automatically creates user-facing changelogs from git commits by analyzing commit history, categorizing… |
| `/codebase-migrate` | Run large codebase migrations and multi-file refactors. Uses the Composio CLI to coordinate issue tracking… |
| `/awesome-codex-skills:competitive-ads-extractor` | Extracts and analyzes competitors' ads from ad libraries (Facebook, LinkedIn, etc.) to understand what… |
| `/awesome-codex-skills:connect-apps` | Connect Claude to external apps via the Composio CLI. Use this skill when the user wants to send emails… |
| `/awesome-codex-skills:connect` | Connect Codex to any app via the Composio CLI. Send emails, create issues, post messages, update databases -… |
| `/awesome-codex-skills:content-research-writer` | Assists in writing high-quality content by conducting research, adding citations, improving hooks, iterating… |
| `/create-plan` | Create a concise plan. Use when a user explicitly asks for a plan related to a coding task. |
| `/datadog-logs` | Query and filter Datadog logs from the shell using the Composio CLI. Run scoped log searches, pivot across… |
| `/deploy-pipeline` | Run end-to-end deploy pipelines across Stripe, Supabase, and Vercel using the Composio CLI. Promote Stripe… |
| `/awesome-codex-skills:developer-growth-analysis` | Analyzes your recent Codex chat history to identify coding patterns, development gaps, and areas for… |
| `/awesome-codex-skills:domain-name-brainstormer` | Generates creative domain name ideas for your project and checks availability across multiple TLDs (.com… |
| `/email-draft-polish` | Draft, rewrite, or condense emails with target tone, length, and audience; use for cold outreach, replies… |
| `/awesome-codex-skills:file-organizer` | Intelligently organizes your files and folders across your computer by understanding context, finding… |
| `/awesome-codex-skills:gh-address-comments` | Help address review/issue comments on the open GitHub PR for the current branch using gh CLI; verify gh auth… |
| `/awesome-codex-skills:gh-fix-ci` | Inspect GitHub PR checks with gh, pull failing GitHub Actions logs, summarize failure context, then create a… |
| `/helium-mcp` | Search real-time news with bias scoring, get live stock/ETF/crypto data with AI analysis, ML options… |
| `/awesome-codex-skills:image-enhancer` | Improves the quality of images, especially screenshots, by enhancing resolution, sharpness, and clarity… |
| `/awesome-codex-skills:internal-comms` | A set of resources to help me write all kinds of internal communications, using the formats that my company… |
| `/awesome-codex-skills:invoice-organizer` | Automatically organizes invoices and receipts for tax preparation by reading messy files, extracting key… |
| `/issue-triage` | Triage Linear or Jira backlogs and run bug sweeps via the Composio CLI. Bulk-fetch issues, dedupe, relabel… |
| `/awesome-codex-skills:langsmith-fetch` | Debug LangChain and LangGraph agents by fetching execution traces from LangSmith Studio. Use when debugging… |
| `/awesome-codex-skills:lead-research-assistant` | Identifies high-quality leads for your product or service by analyzing your business, searching for target… |
| `/awesome-codex-skills:linear` | Manage issues, projects & team workflows in Linear. Use when the user wants to read, create or updates… |
| `/awesome-codex-skills:mcp-builder` | Guide for creating high-quality MCP (Model Context Protocol) servers that enable LLMs to interact with… |
| `/awesome-codex-skills:meeting-insights-analyzer` | Analyzes meeting transcripts and recordings to uncover behavioral patterns, communication insights, and… |
| `/meeting-notes-and-actions` | Turn meeting transcripts or rough notes into crisp summaries with decisions, risks, and owner-tagged action… |
| `/awesome-codex-skills:notion-knowledge-capture` | Capture conversations and decisions into structured Notion pages; use when turning chats/notes into wiki… |
| `/awesome-codex-skills:notion-meeting-intelligence` | Prepare meeting materials with Notion context and Codex research; use when gathering context, drafting… |
| `/awesome-codex-skills:notion-research-documentation` | Research across Notion and synthesize into structured documentation; use when gathering info from multiple… |
| `/awesome-codex-skills:notion-spec-to-implementation` | Turn Notion specs into implementation plans, tasks, and progress tracking; use when implementing… |
| `/paperjsx` | Generate PPTX presentations, DOCX documents, XLSX spreadsheets, and PDF reports from structured JSON input… |
| `/pr-review-ci-fix` | Automated PR review and CI auto-fix for GitHub and GitLab using the Composio CLI. Pulls diffs, fetches… |
| `/awesome-codex-skills:raffle-winner-picker` | Picks random winners from lists, spreadsheets, or Google Sheets for giveaways, raffles, and contests… |
| `/sentry-triage` | Diagnose Sentry issues without copy-pasting stack traces. Uses the Composio CLI to pull issue details… |
| `/awesome-codex-skills:skill-creator` | Guide for creating effective skills. This skill should be used when users want to create a new skill (or… |
| `/awesome-codex-skills:skill-installer` | Install Codex skills into $CODEX_HOME/skills from a curated list or a GitHub repo path. Use when a user asks… |
| `/awesome-codex-skills:skill-share` | A skill that creates new Claude skills and automatically shares them on Slack using Rube for seamless team… |

### nidhinjs/prompt-master

A Claude skill that writes the accurate prompts for any AI tool. Zero tokens or credits wasted. Full context and memory retention. [The version Fenvyr uses](https://github.com/nidhinjs/prompt-master/tree/b9f82f6173b93bc6a2663c131262aa49150ca045).

| Call | What it does |
|---|---|
| `/prompt-master` | Generates optimized prompts for AI tools. Activates only when the user explicitly asks to write, fix… |

### AgriciDaniel/claude-obsidian

Self-organizing AI second brain for Obsidian + Claude Code. Drop any source and Claude reads, links, and files it into one connected knowledge graph…. [The version Fenvyr uses](https://github.com/AgriciDaniel/claude-obsidian/tree/fa71569952a20445cf2b46a35812e593fe7da8f8).

| Call | What it does |
|---|---|
| `/autoresearch` | Run a bounded, source-grounded research loop, draft a cited dossier, and optionally propose a separately… |
| `/canvas` | Create, inspect, and update Obsidian JSON Canvas boards with text, file, link, group, and edge nodes. Use… |
| `/claude-obsidian:defuddle` | Plan optional Defuddle extraction and retain already available local source files through reviewed… |
| `/claude-obsidian:obsidian-bases` | Explain, draft, and validate Obsidian Bases .base files with filters, formulas, properties, summaries, and… |
| `/claude-obsidian:obsidian-markdown` | Explain, draft, or validate Obsidian Flavored Markdown syntax: properties, wikilinks, embeds, callouts… |
| `/save` | Save a user-selected answer, decision, insight, or session summary into an Obsidian vault as one reviewed… |
| `/think` | Apply the Fable-derived 10-stage OBSERVE, OBSERVE, LISTEN, THINK, CONNECT, CONNECT, FEEL, ACCEPT, CREATE… |
| `/wiki-cli` | Detect and use the official Obsidian command-line interface as a read-only vault transport; use for… |
| `/wiki-fold` | Create a bounded, extractive, structurally idempotent rollup of recent Obsidian wiki log entries, with… |
| `/wiki-ingest` | Ingest supplied source material into an Obsidian vault with provenance and claim tracking: pasted text… |
| `/wiki-lint` | Run a deterministic, read-only health check on an Obsidian wiki. Use for lint, vault health check, audit… |
| `/wiki-mode` | Read or configure the vault filing methodology and suggest destinations for planned knowledge creation under… |
| `/wiki-query` | Answer an explicitly vault-scoped question from an Obsidian wiki without changing it. Use when the user… |
| `/wiki-retrieve` | Build, benchmark, diagnose, and query a vault-local contextual BM25 retrieval index with optional… |
| `/wiki` | Initialize, adopt, and route work for a separate Obsidian knowledge vault through the portable… |

### Leonxlnx/cinetic

Cinematic launch films and motion design from code, directed by your coding agent. [The version Fenvyr uses](https://github.com/Leonxlnx/cinetic/tree/07e41b240ad41e3831732b2257e491882b6c4ef3).

| Call | What it does |
|---|---|
| `/cinetic-studio` | Direct, animate, score and finish launch films, motion graphics, kinetic typography, visual stories, product… |
| `/cinetic` | Direct, animate, score and review films using the Cinetic Remotion kit. Use for existing Cinetic projects… |

### 0x0funky/agent-sprite-forge

Agent skills that make 2D game assets: pixel art characters, spritesheets, character animation, tilemaps, effects and whole games you can play in…. [The version Fenvyr uses](https://github.com/0x0funky/agent-sprite-forge/tree/a5c0bc4b8891eda9af8540d3e094da38db07e8fa).

| Call | What it does |
|---|---|
| `/codeart2d` | Explicit-only last resort. Draws game art from code, with no image model - pixel sprites from a PixelSpec… |
| `/generate2dmap` | Plan and build 2D game maps and scenes - top-down and side-scrolling levels, tilemaps, prop packs, parallax… |
| `/generate2dmedia` | The art-route layer of the Forge skills. route_media.py is the one command that generates an image or an… |
| `/generate2dsprite` | Make game-ready 2D characters, creatures, bosses with parts that break off, props, icons and FX as master… |
| `/video2dsprite` | Turn one approved master still into a character's whole animated sprite set - one image-to-video clip per… |

### RinDig/icm-architect

Agent skill: design any process, idea, or problem into an ICM workspace (folder structure as agent architecture), or restructure an existing folder…. [The version Fenvyr uses](https://github.com/RinDig/icm-architect/tree/8bc2f5610d3843b3ffa31a142effe6b6337fef3c).

| Call | What it does |
|---|---|
| `/icm-architect` | Design a process, idea or body of knowledge into an ICM (Interpretable Context Methodology) workspace, where… |

### yusufkaraaslan/Skill_Seekers

Convert documentation websites, GitHub repositories, and PDFs into Claude AI skills with automatic conflict detection. [The version Fenvyr uses](https://github.com/yusufkaraaslan/Skill_Seekers/tree/64140df0668dc5bfe2409ae68b74701248247c99).

| Call | What it does |
|---|---|
| `/skill-seekers` | Use Skill Seekers to look up local documentation, build a reusable agent skill from files, websites or… |
| `/skill-builder` | Automatically detect source types and build AI skills using Skill Seekers. Use when the user wants to create… |

### Orchestra-Research/AI-Research-SKILLs

Comprehensive open-source library of AI research and engineering skills for any AI model. Package the skills and your claude code/codex/gemini agent…. [The version Fenvyr uses](https://github.com/Orchestra-Research/AI-Research-SKILLs/tree/773a52944ba4747a18bd4ae9ade53fff041adcbc).

40 of its 98 skills can be called.

| Call | What it does |
|---|---|
| `/ai-research-skills:autoresearch` | Orchestrates end-to-end autonomous AI research projects using a two-loop architecture. The inner loop runs… |
| `/implementing-llms-litgpt` | Implements and trains LLMs using Lightning AI's LitGPT with 20+ pretrained architectures (Llama, Gemma, Phi… |
| `/mamba-architecture` | State-space model with O(n) complexity vs Transformers' O(n²). 5× faster inference, million-token sequences… |
| `/nanogpt` | Educational GPT implementation in ~300 lines. Reproduces GPT-2 (124M) on OpenWebText. Clean, hackable code… |
| `/rwkv-architecture` | RNN+Transformer hybrid with O(n) inference. Linear time, infinite context, no KV cache. Train like GPT… |
| `/distributed-llm-pretraining-torchtitan` | Provides PyTorch-native distributed LLM pretraining using torchtitan with 4D parallelism (FSDP2, TP, PP… |
| `/huggingface-tokenizers` | Fast tokenizers optimized for research and production. Rust-based implementation tokenizes 1GB in &lt;20… |
| `/sentencepiece` | Language-independent tokenizer treating text as raw Unicode. Supports BPE and Unigram algorithms. Fast (50k… |
| `/axolotl` | Expert guidance for fine-tuning LLMs with Axolotl - YAML configs, 100+ models, LoRA/QLoRA… |
| `/llama-factory` | Expert guidance for fine-tuning LLMs with LLaMA-Factory - WebUI no-code, 100+ models, 2/3/4/5/6/8-bit QLoRA… |
| `/peft-fine-tuning` | Parameter-efficient fine-tuning for LLMs using LoRA, QLoRA, and 25+ methods. Use when fine-tuning large… |
| `/unsloth` | Expert guidance for fast fine-tuning with Unsloth - 2-5x faster training, 50-80% less memory, LoRA/QLoRA… |
| `/nnsight-remote-interpretability` | Provides guidance for interpreting and manipulating neural network internals using nnsight with optional… |
| `/pyvene-interventions` | Provides guidance for performing causal interventions on PyTorch models using pyvene's declarative… |
| `/sparse-autoencoder-training` | Provides guidance for training and analyzing Sparse Autoencoders (SAEs) using SAELens to decompose neural… |
| `/transformer-lens-interpretability` | Provides guidance for mechanistic interpretability research using TransformerLens to inspect and manipulate… |
| `/nemo-curator` | GPU-accelerated data curation for LLM training. Supports text/image/video/audio. Features fuzzy… |
| `/ray-data` | Scalable data processing for ML workloads. Streaming execution across CPU/GPU, supports… |
| `/grpo-rl-training` | Expert guidance for GRPO/RL fine-tuning with TRL for reasoning and task-specific model training |
| `/miles-rl-training` | Provides guidance for enterprise-grade RL training using miles, a production-ready fork of slime. Use when… |
| `/openrlhf-training` | High-performance RLHF framework with Ray+vLLM acceleration. Use for PPO, GRPO, RLOO, DPO training of large… |
| `/simpo-training` | Simple Preference Optimization for LLM alignment. Reference-free alternative to DPO with better performance… |
| `/slime-rl-training` | Provides guidance for LLM post-training with RL using slime, a Megatron+SGLang framework. Use when training… |
| `/torchforge-rl-training` | Provides guidance for PyTorch-native agentic RL using torchforge, Meta's library separating infra from… |
| `/fine-tuning-with-trl` | Fine-tune LLMs using reinforcement learning with TRL - SFT for instruction tuning, DPO for preference… |
| `/verl-rl-training` | Provides guidance for training LLMs with reinforcement learning using verl (Volcano Engine RL). Use when… |
| `/constitutional-ai` | Anthropic's method for training harmless AI through self-improvement. Two-phase approach - supervised… |
| `/llamaguard` | Meta's 7-8B specialized moderation model for LLM input/output filtering. 6 safety categories -… |
| `/nemo-guardrails` | NVIDIA's runtime safety framework for LLM applications. Features jailbreak detection, input/output… |
| `/prompt-guard` | Meta's 86M prompt injection and jailbreak detector. Filters malicious prompts and third-party data for LLM… |
| `/huggingface-accelerate` | Simplest distributed training API. 4 lines to add distributed support to any PyTorch script. Unified API for… |
| `/deepspeed` | Expert guidance for distributed training with DeepSpeed - ZeRO optimization stages, pipeline parallelism… |
| `/training-llms-megatron` | Trains large language models (2B-462B parameters) using NVIDIA Megatron-Core with advanced parallelism… |
| `/pytorch-fsdp2` | Adds PyTorch FSDP2 (fully_shard) to training scripts with correct init, sharding, mixed precision/offload… |
| `/pytorch-lightning` | High-level PyTorch framework with Trainer class, automatic distributed training (DDP/FSDP/DeepSpeed)… |
| `/ray-train` | Distributed training orchestration across clusters. Scales PyTorch/TensorFlow/HuggingFace from laptop to… |
| `/lambda-labs-gpu-cloud` | Reserved and on-demand GPU cloud instances for ML training and inference. Use when you need dedicated GPU… |
| `/modal-serverless-gpu` | Serverless GPU cloud platform for running ML workloads. Use when you need on-demand GPU access without… |
| `/skypilot-multi-cloud-orchestration` | Multi-cloud orchestration for ML workloads with automatic cost optimization. Use when you need to run… |
| `/awq-quantization` | Activation-aware weight quantization for 4-bit LLM compression with 3x speedup and minimal accuracy loss… |

### MengTo/Skills

Agent skills for designers and builders using Codex, Claude, Cursor, and other AI coding agents. At DesignCode, I teach courses on using AI tools to…. [The version Fenvyr uses](https://github.com/MengTo/Skills/tree/e822e1e038c94172ed35ecf986c81249795bb7a8).

40 of its 310 skills can be called.

| Call | What it does |
|---|---|
| `/3d-cloth-material` | Build convincing woven cloth in Three.js, with a thread-level weave normal map, sheen and anisotropic… |
| `/3d-construction-sequence` | Animate existing Three.js architecture or equipment assembling from a structural wireframe into finished… |
| `/3d-falling-leaves` | Build recognizable falling leaves in world space using instanced geometry, independent tumble, coupled… |
| `/3d-feature-objects` | Build a responsive feature grid with individual lit 3D objects that turn on hover and ease back into their… |
| `/3d-floorplan-intro` | Turn any Three.js 3D architectural or spatial scene into a floorplan-first loading intro that begins as a… |
| `/3d-four-seasons` | Add coordinated spring, summer, fall, and winter states to a 3D scene, blending foliage, sunlight, sky… |
| `/3d-harbour-water` | Build sheltered waterfronts in Three.js with depth-aware reflections of docks and signs, rain rings, boats… |
| `/3d-high-poly-models` | Create or integrate highly detailed 3D models with smooth silhouettes, shaped surfaces, believable bevels… |
| `/3d-high-resolution-textures` | Build sharp, physically coherent high-resolution materials for 3D rendering with appropriate PBR maps, texel… |
| `/3d-kasumidera-ultra-realism` | Build or art-direct walkable Three.js environments in Kasumidera’s painterly ultra-realism style. Use for… |
| `/3d-metal-material` | Build hyperrealistic PBR metal in Three.js: steel, brass, gold, copper and iron as true conductors… |
| `/3d-modular-buildings` | Model human-scale buildings for a real-time 3D environment. Use for believable streets, waterfront… |
| `/3d-orbit-inspect-demo` | Make a 3D object lean around on hover and open a full inspect view on click. Hover is a damped, bounded… |
| `/3d-paper-material` | Build a paper sheet in Three.js that reads as paper up close — washi, cotton rag or kraft with baked fibre… |
| `/3d-retina-resolution` | Render a 3D canvas sharply on Retina and HiDPI displays, including explicit 200 percent resolution… |
| `/3d-sky-background` | Create a camera-correct sky background for a 3D scene with a procedural atmosphere or panorama, horizon… |
| `/3d-sky-rays` | Add sun shafts and crepuscular rays to a Three.js or equivalent 3D scene, using scene occlusion, a projected… |
| `/3d-survey-scan` | Add a replayable world-space survey pulse to an existing Three.js scene. Use for a cyan scanner that briefly… |
| `/3d-ultra-realistic-water` | Build an ultra-realistic open ocean in Three.js with a deep-water Gerstner spectrum shaded per pixel from… |
| `/3d-underwater-god-rays` | Add volumetric underwater god rays to a Three.js scene, marching one drifting swell field along every view… |
| `/3d-virtual-tour` | Build guided and interactive virtual tours through a 3D environment with authored camera paths, room and… |
| `/3d-wood-lighting-scorecard` | Light carved wood in a dark room in three.js, with procedural grain and pores, one warm key through a… |
| `/3d-wood-material` | Build convincing timber for Three.js as one procedural MeshPhysicalMaterial with growth rings, cathedral… |
| `/animate-a-station-sign` | Build an illuminated station sign in a Three.js room with a Japanese title, sweeping text changes, cached… |
| `/animate-ashwyrm-moves` | Retarget, bake and audit the 25-action Ashwyrm or Ivory Knight motion library on another HumGen character in… |
| `/animate-procedural-birds` | Build and animate a small bird in Three.js with a recognizable species silhouette, folding wings… |
| `/build-a-cyberpunk-room` | Build a compact, explorable cyberpunk room in Three.js with practical lighting, a lived-in workbench, a… |
| `/build-ashwyrm-character` | Build or repair an Ashwyrm-style modular fantasy character from approved art, separate Tripo meshes and a… |
| `/build-readable-3d-books` | Build an interactive bookshelf in a 3D scene. Use when a visitor should be able to lift a physical book… |
| `/control-camera-lenses` | Add photographic focal length, sensor fit, subject tracking and depth-aware shallow focus to a Three.js… |
| `/endless-riding-parallax` | Use for motorcycle rides and endless runners that need nearby ground to pass quickly while a distant castle… |
| `/forest-floor-specimen` | Model an animated 3D botanical study with fern fronds, folded pinnae, a moss cushion and grounded stones for… |
| `/hover-particle-dissolve` | Make a hovered 3D surface break into grains around the actual pointer hit and reassemble when the pointer… |
| `/inspect-game-cartridges` | Build a collectible game cartridge in Three.js that lifts from a shelf, turns through 360 degrees and… |
| `/interactive-topography` | Create thin elevation contours for a historical map and a raised relief view with interactive years… |
| `/light-a-threejs-workspace` | Construct a procedural Three.js desk interior with textured furniture, a window and blinds, shadowed… |
| `/light-shallow-focus-groves` | Compose a three-dimensional woodland behind a portrait or product hero. Use for sunlit leaves, canopy-cut… |
| `/model-retro-consoles` | Model a display of vintage consoles, wired controllers and a beige CRT computer in Three.js. Use for close… |
| `/model-threejs-control-icons` | Model and light detailed Three.js icons for small interface controls. Use for miniature objects, physically… |
| `/perching-butterfly` | Animate a small 3D butterfly that banks in flight, approaches an actual plant surface, settles with hinged… |

### jakubkrehel/skills

A collection of agent skills that help you build great interfaces. [The version Fenvyr uses](https://github.com/jakubkrehel/skills/tree/e52d6b0e8a73d7ada534e7db0130e9b2a3c4256c).

| Call | What it does |
|---|---|
| `/afk` | Works through a project while you're away, finding improvements and new ideas, building the best of them on… |
| `/better-accessibility` | Reviews and fixes keyboard and focus behavior, ARIA, accessible names, forms, screen-reader announcements… |
| `/better-colors` | Builds and checks color systems by generating palettes, naming semantic tokens, converting between formats… |
| `/better-interface` | Reviews a screen, flow or whole interface across accessibility, layout, writing, typography, color, UI… |
| `/better-layout` | Sets grouping, alignment, reading order, responsive structure and room for translated text, so a layout… |
| `/better-motion` | Decides what should animate and builds it, with exact values for duration, easing, scale and distance and… |
| `/better-typography` | Sets and reviews how text renders, from the type scale and spacing to font features, wrapping, truncation… |
| `/better-ui` | Polishes surfaces and icons with exact values for border radius, optical alignment, shadows and icon states. |
| `/better-writing` | Writes and reviews interface copy, from labels and errors to empty states and confirmations, so it matches… |
| `/break` | Renders a component you choose under every scenario that can reach it on a temporary page and stress tests it. |
| `/build-design` | Builds UI from a Figma file or a design image so it matches the design, using the project's existing tokens… |
| `/explain-interface` | Explains how a website, a visual effect or an animation was built, from a live URL or a screenshot. |
| `/interface-review` | Reviews a branch, pull request or uncommitted change for the interface problems it introduced or regressed… |
| `/state-machine` | Renders every state of a component you choose on a throwaway page, with mock data and a switcher, so you can… |
| `/upskill` | Studies a project and your past agent sessions on it, proposes the skills, hooks and automations that would… |
| `/variant` | Builds variants of a component for you to compare and refine. Once you choose one, it removes the picker and… |
| `/viewport-audit` | Audits your app at every width from phone to desktop, fixes what breaks or looks awkward and saves annotated… |

### patch-gg/pixelfx

244 pixel art effects, every one a small piece of code. Plus a Claude Code skill to make your own. [The version Fenvyr uses](https://github.com/patch-gg/pixelfx/tree/5294518ce7c72e48b6100a744596e0acf57f2826).

| Call | What it does |
|---|---|
| `/pixelfx` | Make pixel art effects and sprite animations in code with the pixelfx library, which has 244 ready-made… |

### DeadInternetStudios/100x-engineer-skill

100x is a skill by a former Cursor engineer that turns prompts into formally verified, production-ready code. [The version Fenvyr uses](https://github.com/DeadInternetStudios/100x-engineer-skill/tree/9b1c8be5fb27fde9682f1b7e830227a9a0d21132).

| Call | What it does |
|---|---|
| `/100x-adhd` | Use for /100x-adhd, or when the owner wants short back and forth: 'adhd mode', 'go back and forth with me'… |
| `/100x-bakeoff` | Use for /100x-bakeoff, or when the owner asks whether 100x makes better prototypes than the same agent… |
| `/100x-continue` | Use for /100x-continue, or when a 100x run stopped and the owner says to pick it up: 'continue the run'… |
| `/100x-cook` | Use for /100x-cook, or when the owner gives one simple idea and wants the finished product back: 'let it… |
| `/100x-grind` | Use for /100x-grind, or when the owner wants work judged and fixed until a judge says yes: 'grind it', 'keep… |
| `/100x-judge` | Use for /100x-judge, or when the owner wants a second model to judge what 100x already built: 'judge it'… |
| `/100x-mockup` | Use for /100x-mockup, or when the owner wants to see an idea as running code fast: 'mock it up', 'just show… |
| `/100x-overnight` | Use for /100x-overnight, or when the owner is leaving and wants finished prototypes waiting: 'while I… |
| `/100x-report` | Use for /100x-report, or when the owner comes back and asks what 100x finished: 'what got built', 'show me… |
| `/100x-setup` | Use for /100x-setup, or when the owner wants to choose the models, effort or judge for 100x, or a 100x… |
| `/100x-solo` | Use for /100x-solo, or when the owner wants a whole 100x run done by this one model in this one chat, with… |
| `/100x-status` | Use for /100x-status, or when the owner asks where a 100x project is at: 'where are we at', 'explain where… |
| `/100x-wrapup` | Use for /100x-wrapup, or when a deadline is close and a project must just work: 'wrap it up', 'I have until… |
| `/100x` | Use when the owner types 100x, with or without a brief: a bug to fix, a feature to add or an app to build… |
| `/unslop-text` | Rewrites padded, stock or stiff text so it reads plain and natural, then checks the result: a changed… |

### Ryze-AI-Adgent/open-seo-mcp-claude-skills

Claude skills for SEO audits, keyword research, rank tracking, and AI referral analysis using the Ryze AI MCP connector. [The version Fenvyr uses](https://github.com/Ryze-AI-Adgent/open-seo-mcp-claude-skills/tree/27c5c4909cabaa6bc0335f0b5c87d74fd62bdd02).

| Call | What it does |
|---|---|
| `/ai-visibility` | Measure real AI-engine visibility - traffic from ChatGPT, Perplexity, Claude, Gemini and which pages they… |
| `/backlink-check` | Backlink profile for any domain - referring domains, authority, anchors, new/lost links, and a side-by-side… |
| `/competitor-gap` | Find keywords a competitor ranks for that the user's site doesn't - the content gap, prioritized by volume… |
| `/content-brief` | SERP-driven content brief for a target keyword - what ranks, what to cover, headings, questions, internal… |
| `/keyword-research` | Keyword research from a seed topic - ideas, real Google volume/CPC, intent, difficulty, clustered into a… |
| `/rank-tracking` | Rank tracking without a tracker subscription - position movers between any two periods from real Search… |
| `/open-seo-mcp-claude-skills:seo-audit` | Full SEO audit of a site from its real Search Console + GA4 data - indexation health, CTR anomalies… |
| `/seo-vs-ads` | Find money leaking between search ads and SEO - queries you pay for while already ranking organically, and… |

### Jakeschincariol/youtube-agent-skill

Eleven Claude skills that run a YouTube channel: scripts off 21 hook formulas with a scored hook, title and thumbnail linted as one pairing, an edit…. [The version Fenvyr uses](https://github.com/Jakeschincariol/youtube-agent-skill/tree/a2feb2104981a375ffd4f87ee04f4f5344ac43c6).

| Call | What it does |
|---|---|
| `/yt-audit` | Audit a YouTube channel end to end - packaging, consistency, the first fifteen seconds, and what to fix… |
| `/yt-chapters` | Write YouTube chapters from a transcript, validated against YouTube's own rules so they actually render. Use… |
| `/yt-comment` | Draft replies to YouTube comments in the creator's voice, triaged by which ones are worth answering. Use for… |
| `/yt-edit` | Turn a raw recording's transcript into an edit decision list - dead air, filler cues and retakes, with… |
| `/yt-package` | Write and lint the title and thumbnail for a YouTube video as one pairing, checking truncation, duplication… |
| `/yt-plan` | Plan a week or a month of YouTube uploads - what to post, when, and in what order, sized to the creator's… |
| `/yt-retention` | Read a YouTube Studio audience-retention export and find where viewers actually leave, then say what to… |
| `/yt-script` | Write a YouTube video script from a raw idea - hook options off 21 formulas, scored, then the full spoken… |
| `/yt-seo` | Write the description, tags and search-facing text for a YouTube video, aimed at the query a real person… |
| `/yt-shorts` | Find the Shorts hiding inside a long video and write them, using the transcript to pick self-contained… |
| `/yt-viral` | Find what is actually working in the user's niche on YouTube and rank it by how far each video beat its own… |

### Jeffallan/claude-skills

71 Specialized Skills for Full-Stack Developers. Transform Claude Code into your expert pair programmer. [The version Fenvyr uses](https://github.com/Jeffallan/claude-skills/tree/2a775921812cc1621a104c29adc2a72d0d243b9d).

40 of its 71 skills can be called.

| Call | What it does |
|---|---|
| `/angular-architect` | Generates Angular 21+ standalone components, configures advanced routing with lazy loading and guards… |
| `/api-designer` | Use when designing REST or GraphQL APIs, creating OpenAPI specifications, or planning API architecture… |
| `/architecture-designer` | Use when designing new high-level system architecture, reviewing existing designs, or making architectural… |
| `/atlassian-mcp` | Integrates with Atlassian products to manage project tracking and documentation via MCP protocol. Use when… |
| `/chaos-engineer` | Designs chaos experiments, creates failure injection frameworks, and facilitates game day exercises for… |
| `/cli-developer` | Use when building CLI tools, implementing argument parsing, or adding interactive prompts. Invoke for… |
| `/cloud-architect` | Designs cloud architectures, creates migration plans, generates cost optimization recommendations, and… |
| `/code-documenter` | Generates, formats, and validates technical documentation — including docstrings, OpenAPI/Swagger specs… |
| `/code-reviewer` | Analyzes code diffs and files to identify bugs, security vulnerabilities (SQL injection, XSS, insecure… |
| `/cpp-pro` | Writes, optimizes, and debugs C++ applications using modern C++20/23 features, template metaprogramming, and… |
| `/csharp-developer` | Use when building C# applications with .NET 10+, ASP.NET Core APIs, or Blazor web apps. Builds REST APIs… |
| `/database-optimizer` | Optimizes database queries and improves performance across PostgreSQL and MySQL systems. Use when… |
| `/debugging-wizard` | Parses error messages, traces execution flow through stack traces, correlates log entries to identify… |
| `/devops-engineer` | Creates Dockerfiles, configures CI/CD pipelines, writes Kubernetes manifests, and generates Terraform/Pulumi… |
| `/django-expert` | Use when building Django web applications or REST APIs with Django REST Framework. Invoke when working with… |
| `/django-storages-s3` | Use when configuring Django to store static and media files on AWS S3 with django-storages. Invoke when… |
| `/dotnet-core-expert` | Use when building .NET 10+ applications with minimal APIs, clean architecture, or cloud-native… |
| `/embedded-systems` | Use when developing firmware for microcontrollers, implementing RTOS applications, or optimizing power… |
| `/fastapi-expert` | Use when building high-performance async Python APIs with FastAPI and Pydantic V2. Invoke to create REST… |
| `/feature-forge` | Conducts structured requirements workshops to produce feature specifications, user stories, EARS-format… |
| `/fine-tuning-expert` | Use when fine-tuning LLMs, training custom models, or adapting foundation models for specific tasks. Invoke… |
| `/firebase-expert` | Builds, secures and reviews Firebase apps with the modular JS SDK (firebase 13), firebase-admin 14 and Cloud… |
| `/flask-expert` | Builds, modernizes and audits Flask 3.x applications: application factories and blueprints, Flask-SQLAlchemy… |
| `/flutter-expert` | Use when building cross-platform applications with Flutter 3+ and Dart. Invoke for widget development… |
| `/fullstack-guardian` | Builds security-focused full-stack web applications by implementing integrated frontend and backend… |
| `/game-developer` | Use when building game systems, implementing Unity/Unreal Engine features, or optimizing game performance… |
| `/golang-pro` | Implements concurrent Go patterns using goroutines and channels, designs and builds microservices with gRPC… |
| `/graphql-architect` | Use when designing GraphQL schemas, implementing Apollo Federation, or building real-time subscriptions… |
| `/java-architect` | Use when building, configuring, or debugging enterprise Java applications with Spring Boot 3.x… |
| `/javascript-pro` | Writes, debugs, and refactors JavaScript code using modern ES2025+ features, async/await patterns, ESM… |
| `/kotlin-specialist` | Provides idiomatic Kotlin implementation patterns including coroutine concurrency, Flow stream handling… |
| `/kubernetes-specialist` | Use when deploying or managing Kubernetes workloads. Invoke to create deployment manifests, configure pod… |
| `/laravel-specialist` | Build and configure Laravel 12+ applications, including creating Eloquent models and relationships… |
| `/legacy-modernizer` | Designs incremental migration strategies, identifies service boundaries, produces dependency maps and… |
| `/mcp-developer` | Use when building, debugging, or extending MCP servers or clients that connect AI systems with external… |
| `/microservices-architect` | Designs distributed system architectures, decomposes monoliths into bounded-context services, recommends… |
| `/ml-pipeline` | Designs and implements production-grade ML pipeline infrastructure: configures experiment tracking with… |
| `/monitoring-expert` | Configures monitoring systems, implements structured logging pipelines, creates Prometheus/Grafana… |
| `/nestjs-expert` | Creates and configures NestJS modules, controllers, services, DTOs, guards, and interceptors for… |
| `/nextjs-developer` | Use when building Next.js 16+ applications with App Router, server components, or server actions. Invoke to… |

### zubair-trabzada/geo-seo-claude

GEO-first SEO skill for Claude Code. Comprehensive AI search optimization for any website — citability scoring, AI crawler analysis, brand…. [The version Fenvyr uses](https://github.com/zubair-trabzada/geo-seo-claude/tree/989cae01e8ebbc42a9ec798eb9e7cb423f5ec89c).

| Call | What it does |
|---|---|
| `/geo` | GEO-first SEO analysis tool. Optimizes websites for AI-powered search engines (ChatGPT, Claude, Perplexity… |
| `/geo-audit` | Full website GEO+SEO audit with parallel subagent delegation. Orchestrates a comprehensive Generative Engine… |
| `/geo-brand-mentions` | Brand mention and authority scanner for AI visibility. Analyzes brand presence across platforms that AI… |
| `/geo-citability` | AI citability scoring and optimization. Analyzes web page content to determine how likely AI systems… |
| `/geo-compare` | Monthly delta tracking and progress reporting for GEO clients. Compares two GEO audits (baseline vs… |
| `/geo-content` | Content quality and E-E-A-T assessment for AI citability — evaluate experience, expertise… |
| `/geo-crawlers` | AI crawler access analysis. Checks robots.txt, meta tags, and HTTP headers to determine which AI crawlers… |
| `/geo-llmstxt` | Analyzes and generates llms.txt files -- the emerging standard for helping AI systems understand website… |
| `/geo-platform-optimizer` | Platform-specific AI search optimization — audit and optimize for Google AI Overviews, ChatGPT, Perplexity… |
| `/geo-proposal` | Auto-generate a professional, client-ready GEO service proposal from audit data. Creates a full proposal in… |
| `/geo-prospect` | CRM-lite for managing GEO agency prospects and clients. Track leads through the full sales pipeline: Lead →… |
| `/geo-report-pdf` | Generate a professional PDF report from a GEO audit using pandoc + Chrome headless. Converts… |
| `/geo-report` | Generate a professional, client-facing GEO report combining all audit results into a single deliverable with… |
| `/geo-schema` | Schema.org structured data audit and generation optimized for AI discoverability — detect, validate, and… |
| `/geo-technical` | Technical SEO audit with GEO-specific checks — crawlability, indexability, security, performance, SSR, and… |
| `/geo-update` | Pull the latest GEO-SEO skill updates from the upstream repository. Compares installed files against the… |

### AgriciDaniel/claude-ads

Claude-first paid-media operations skill for Claude Code across 12 ad platforms (Google, Meta, YouTube, LinkedIn, TikTok, Microsoft, Apple, Amazon…. [The version Fenvyr uses](https://github.com/AgriciDaniel/claude-ads/tree/c2b4bd3f2194a4d8de8b9f015d9806b0cb71f9e8).

| Call | What it does |
|---|---|
| `/ads-amazon` | Audit Amazon Ads Sponsored Products, Sponsored Brands, Sponsored Display, DSP, ACOS, TACOS, ASIN targeting… |
| `/ads-apple` | Audit Apple Ads Search Match, App Store placements, custom product pages, AdServices and AdAttributionKit… |
| `/ads-attribution` | Audit cross-platform attribution, conversion definitions, reporting windows, GA4, AdServices, MMPs, and… |
| `/ads-audit` | Run a complete multi-platform paid advertising account audit with deterministic diagnostics, platform… |
| `/ads-budget` | Plan and review paid-media budget allocation, bidding strategy, pacing, marginal return, and ROAS targets… |
| `/ads-competitor` | Research competitor paid ads, messaging, formats, landing pages, Google Ads Transparency, and Meta Ad… |
| `/ads-create` | Write paid-ad concepts, copy, and creative briefs from a brand profile; text only, no image files or video… |
| `/ads-creative` | Audit paid-ad copy, images, video hooks, creative diversity, format coverage, message match, and creative… |
| `/ads-dna` | Extract a public-safe brand and offer profile from an authorized website. Triggers on: brand DNA, brand… |
| `/ads-generate` | Render paid-ad image files from an approved creative brief via a configured provider; writes no copy or… |
| `/ads-google` | Audit Google Ads Search, Shopping, Performance Max, PMax, Demand Gen, GAQL export, search terms, negative… |
| `/ads-landing` | Audit paid-ad landing pages for message match, mobile UX, forms, tracking, and conversion friction via… |
| `/ads-launch` | Draft a campaign launch and prepare an approved apply plan through capability-gated adapters with rollback… |
| `/ads-linkedin` | Audit LinkedIn Ads Insight Tag, Lead Gen Forms, ABM campaigns, Thought Leader Ads, professional audiences… |
| `/ads-math` | Calculate paid-media CPA, CPL, CPC, CPM, ROAS, MER, break-even targets, contribution margin, LTV:CAC, and… |
| `/ads-meta` | Audit Meta Ads (Facebook and Instagram), Pixel, Events Manager, Advantage+, creative diversity, audiences… |
| `/ads-microsoft` | Audit Microsoft Advertising (Bing Ads) UET, search and audience campaigns, Google Ads imports, syndication… |
| `/ads-monitor` | Monitor weekly pacing, delivery, post-launch performance, creative fatigue, tracking health, policy status… |
| `/ads-optimize` | Optimize campaign bids and budget with a reversible draft change, counter-hypothesis, and rollback. Campaign… |
| `/ads-photoshoot` | Generate rights-cleared product photography variants from an authorized product image. Triggers on: product… |
| `/ads-pinterest` | Audit Pinterest Ads promoted Pins, catalog sales, shopping ads, Pinterest Tag, Performance+, and visual… |
| `/ads-plan` | Build paid-advertising strategy, media plan, channel architecture, budget cadence, and a prioritized test… |
| `/ads-reddit` | Audit Reddit Ads community targeting, conversation ads, Reddit Pixel, dynamic product ads, catalog… |
| `/ads-report` | Render a client Markdown, HTML, or PDF report from a validated Claude Ads JSON audit bundle with calibrated… |
| `/ads-research` | Refresh stale paid-ads API, policy, benchmark, and GitHub research sources, handling expired refresh_due… |
| `/ads-server-side-tracking` | Audit server-side tracking, sGTM, Meta CAPI, TikTok Events API, browser/server deduplication, event_id… |
| `/ads-setup` | Onboard a new paid-media client and set up KPI, data-source, privacy, credential-reference, and account… |
| `/ads-snapchat` | Audit Snapchat Ads Snap Pixel, AR Lens ads, app-install campaigns, catalog formats, mobile creative, and… |
| `/ads-test` | Design one paid-ad A/B test or experiment and read it out: preregistered hypothesis, power, sample size… |
| `/ads-tiktok` | Audit TikTok Ads Pixel, Smart+, TikTok Shop, GMV Max, Spark Ads, mobile creative, and attribution… |
| `/ads-validate` | Validate the Claude Ads run bundle, schemas, maturity, capabilities, ownership-manifest uninstall, and… |
| `/ads-x` | Audit X Ads (Twitter Ads) promoted posts, conversation targeting, X Pixel, keyword targeting, brand safety… |
| `/ads-youtube` | Audit YouTube Ads Shorts, skippable in-stream, pre-roll, bumper, CTV campaigns, video creative, brand… |
| `/claude-ads:ads` | Source-grounded paid advertising across Google, Meta, YouTube, LinkedIn, TikTok, Microsoft, Apple, Amazon… |

### nicobailon/visual-explainer

Agent skill that generates rich HTML pages or slide decks for diagrams, diff reviews, plan audits, data tables, and project recaps. [The version Fenvyr uses](https://github.com/nicobailon/visual-explainer/tree/916b21212eac7ed002d00ef5dd12695099775521).

| Call | What it does |
|---|---|
| `/visual-explainer` | Generate self-contained HTML visual explanations for systems, code changes, plans, data, and technical… |

### huggingface/skills

Give your agents the power of the Hugging Face ecosystem. [The version Fenvyr uses](https://github.com/huggingface/skills/tree/a59341a672191f53d63157755606af3c3c3b2194).

| Call | What it does |
|---|---|
| `/hf-cli` | Requires a terminal. Hugging Face Hub CLI (`hf`): download, upload and manage models, datasets, Spaces… |
| `/hf-cloud-aws-context-discovery` | Discover the user's local AWS context (active profile, region, account ID, caller identity) at the start of… |
| `/hf-cloud-python-env-setup` | Set up an isolated Python environment for SageMaker / AWS work, with the right Python version and current… |
| `/hf-cloud-sagemaker-deployment-planner` | Plan and coordinate the deployment of a model to Amazon SageMaker AI. Use this skill whenever the user wants… |
| `/hf-cloud-sagemaker-iam-preflight` | Ensure a usable SageMaker execution role exists before deploying or training. Use this skill whenever about… |
| `/hf-cloud-sagemaker-production-defaults` | Create a SageMaker endpoint (real-time, real-time scale-to-zero, or async) with autoscaling, CloudWatch… |
| `/hf-cloud-serving-image-selection` | Pick the right serving container for a SageMaker model deployment and find its current image URI. Use this… |
| `/hf-mem` | Estimate the GPU memory needed to run a Hugging Face model (weights, KV cache and inference overhead) and… |
| `/huggingface-datasets` | Use this skill for Hugging Face Dataset Viewer API workflows that fetch subset/split metadata, paginate… |
| `/huggingface-gradio` | Build Gradio web UIs and demos in Python. Use when creating, modifying, debugging, or answering questions… |
| `/huggingface-papers` | Look up and read Hugging Face paper pages in markdown, and use the papers API for structured metadata such… |
| `/huggingface-spaces` | Build, deploy, and maintain applications on Hugging Face Spaces — Gradio / Docker / Static SDKs, ZeroGPU and… |
| `/huggingface-trackio` | Track and visualize ML training experiments with Trackio. Use when logging metrics during training (Python… |
| `/huggingface-vision-trainer` | Trains and fine-tunes vision models for object detection (D-FINE, RT-DETR v2, DETR, YOLOS), image… |
| `/huggingface-zerogpu` | AI demos and GPU compute with Gradio Spaces and Hugging Face Spaces ZeroGPU. Use when writing or reviewing… |
| `/train-sentence-transformers` | Train or fine-tune sentence-transformers models across `SentenceTransformer` (bi-encoder, dense or static… |
| `/transformers-js` | Use Transformers.js to run state-of-the-art machine learning models directly in JavaScript/TypeScript… |
| `/trl-training` | Post-train LLMs with TRL (Transformers Reinforcement Learning) — SFT, DPO, GRPO, KTO, and reward-model… |
| `/hf-share-trace` | Share or publish agent session traces to Hugging Face Hub (natively renders Claude Code, Codex, Pi… |
| `/hf-space-static` | Publish or update a static HTML/CSS/JS website, report, or browser artifact on Hugging Face Spaces. Use only… |
| `/hf-jobs` | Run batch Python (uv scripts) or Docker workloads on Hugging Face Jobs cloud CPUs and GPUs with the hf_jobs… |
| `/hf-sandbox` | Provision and drive stateful, interactive Linux cloud sandboxes (CPU or GPU) on Hugging Face infrastructure… |
| `/hf-space-artifact` | Create and publish a Hugging Face Space as a live, shareable artifact: dashboards, charts, interactive… |

### Agents365-ai/drawio-skill

Agent skill that turns natural language, code, Terraform/K8s, Docker Compose, CI pipelines, SQL, OpenAPI, AsyncAPI, Protobuf and GraphQL into…. [The version Fenvyr uses](https://github.com/Agents365-ai/drawio-skill/tree/a0f91f2bf809014d8fa6981454a268f857fdaf3c).

| Call | What it does |
|---|---|
| `/drawio-skill` | Create and edit draw.io/diagrams.net diagrams as editable `.drawio` files. Covers architecture… |

### remotion-dev/skills

Agent Skills. [The version Fenvyr uses](https://github.com/remotion-dev/skills/tree/82b4a2d87e24bab5384976b91a8aa2ed3da4162a).

| Call | What it does |
|---|---|
| `/remotion-best-practices` | Router for all Remotion skills |
| `/remotion-captions` | Add and style captions |
| `/remotion-create` | Create a new Remotion video |
| `/remotion-docs` | Search Remotion documentation |
| `/remotion-elements` | Find and import elements other people have shared |
| `/remotion-interactivity` | Structure markup so it becomes editable in Remotion Studio |
| `/remotion-license` | Learn about Remotion's License and buy a Company License |
| `/remotion-maps` | Create map videos |
| `/remotion-markup` | Best practices for writing Remotion markup |
| `/remotion-multimedia` | Interacting with Mediabunny |
| `/remotion-render` | Export as video, audio or still |
| `/remotion-saas` | Build an app with Remotion |
| `/remotion-studio` | Preview and edit your video |
| `/remotion-upgrade` | Upgrade Remotion and skills |

### arjun988/blender-skills

94 specialist Blender skills for Cursor, Claude Code, Kiro & Codex -> MCP-powered production pipeline from blockout to engine export. [The version Fenvyr uses](https://github.com/arjun988/blender-skills/tree/7867ac6d76b274f6b7fce65d53d996e4aed3ef2c).

40 of its 95 skills can be called.

| Call | What it does |
|---|---|
| `/analog-found-footage-horror` | Analog, VHS, CRT, and found-footage horror aesthetics for Blender shots including camera imperfections and… |
| `/animation` | Game-ready animation in Blender including walk/run/idle cycles, combat, mechanical animation, camera… |
| `/anime-style` | Anime and cel-shaded art direction for Blender with hard color breaks, toon shaders, clean silhouettes, and… |
| `/apocalypse-worlds` | Apocalyptic and dystopian world art direction for Blender including post-apocalyptic, zombie, alien… |
| `/archviz` | Architectural visualization in Blender for interiors/exteriors with real-world scale, camera composition… |
| `/asset-optimization` | Validates and optimizes Blender assets for polycount, topology, UV efficiency, material count, naming… |
| `/biome-worlds` | Biome and setting art direction for Blender covering underwater, desert, arctic, jungle, underground, and… |
| `/blender-director` | Use when starting any Blender asset task, planning a production pipeline, coordinating multiple disciplines… |
| `/blender-modeler` | Core Blender modeling specialist for Edit Mode, modifiers, collections, precision modeling, and scene… |
| `/body-horror-style` | Body horror art direction for Blender focusing on flesh wrongness, mutation, fusion, and visceral material… |
| `/brutalist-mood` | Brutalist and concrete-monument mood direction for Blender architecture and scenes with raw concrete… |
| `/camera-cinematography` | Cinematic camera work in Blender including framing, lenses, composition, camera animation, and shot language… |
| `/cartoon-style` | Cartoon art direction for Blender with squash-stretch readable shapes, bold colors, and graphic silhouettes… |
| `/character-archetypes` | Character archetype art direction for Blender covering fantasy races, horror creatures, roles (knight… |
| `/character-artist` | AAA character modeling for human anatomy, stylization, facial topology, clothing, hair, and animation-ready… |
| `/chibi-style` | Chibi and SD proportion art direction for Blender characters with oversized heads, simplified anatomy, and… |
| `/cloth-sim` | Garment blockout, cloth simulation, pin groups, and bake to shape keys or caches for characters and props in… |
| `/collision-proxy` | Collision proxy authoring for games including UCX/UHX naming, convex hulls, capsules, and simple collider… |
| `/comic-book-style` | Comic book and graphic-novel art direction for Blender with ink-line emphasis, halftone cues, and… |
| `/compositing` | Blender compositor workflows for beauty stacks, render passes, color grade, glare, and delivery outputs via… |
| `/cosmic-eldritch-horror` | Cosmic, eldritch, and Lovecraftian horror art direction for Blender with non-Euclidean cues, impossible… |
| `/cozy-wholesome-mood` | Cozy, cute, wholesome, relaxing, and peaceful mood direction for Blender assets and scenes. |
| `/creature-artist` | AAA creature modeling for fantasy, aliens, monsters, and organic creature design with believable anatomy and… |
| `/dark-gritty-mood` | Dark, grim, gritty, rusty, abandoned, decayed, industrial, lonely, and melancholic mood direction for Blender. |
| `/dream-surreal-mood` | Dreamlike, surreal, mysterious, mystical, hopeful, and chaotic mood direction for Blender scenes. |
| `/dream-weirdcore-style` | Dreamcore, weirdcore, and traumacore-inspired art direction for Blender with nostalgic wrongness, liminal… |
| `/environment-artist` | AAA environment art for modular kits, buildings, terrain, vegetation, architecture, and scene composition… |
| `/export-pipeline` | Production export from Blender to FBX, GLTF, OBJ, USD, and Alembic with scale, pivot, rotation, normals… |
| `/fantasy-worlds` | Fantasy world-building art direction for Blender covering medieval, high fantasy, dark fantasy, and urban… |
| `/folk-horror-style` | Folk horror art direction for Blender with rural ritual uncanny, pastoral daylight dread, and… |
| `/frutiger-aero-style` | Frutiger Aero art direction for Blender with glossy skeuomorphism, aqua UI cues, nature-tech optimism, and… |
| `/genre-action-combat` | Art direction for action, hack-and-slash, beat 'em up, and fighting-game readable combat spaces and prop… |
| `/genre-card-party-idle` | Art direction for card games, deck builders, party games, idle/incremental, educational, and rhythm game… |
| `/genre-metroidvania-roguelike` | Art direction for metroidvania, roguelike, and roguelite games in Blender with biome gates, room modules… |
| `/genre-narrative-vn` | Art direction for visual novel, interactive movie, walking simulator, and story-driven presentation spaces… |
| `/genre-open-world-sandbox` | Art direction for open world and sandbox games in Blender with biome landmarks, traversable scale, and… |
| `/genre-puzzle-platformer` | Art direction for puzzle and platformer games in Blender with readable interactables, jump volumes, and… |
| `/genre-racing-sports` | Art direction for racing and sports games in Blender with track landmarks, stadium kits, and high-speed… |
| `/genre-rpg` | Art direction for RPG, JRPG, CRPG, ARPG, and MMORPG worlds in Blender including loot rarity reads and region… |
| `/genre-shooter` | Art direction for FPS, TPS, shooter, battle royale, and extraction-shooter maps and props in Blender with… |

### backnotprop/pstack

Use pstack with claude, codex, pi, antigravity - Skills and principles for rigorous AI-assisted engineering. [The version Fenvyr uses](https://github.com/backnotprop/pstack/tree/b5c32a3cc6cf2cefbaf1e5c35b933d614635ad5f).

40 of its 63 skills can be called.

| Call | What it does |
|---|---|
| `/pstack:architect` | Sketch types, signatures, and module structure before code, then stay in the loop while implementation fills… |
| `/arena` | Spawn N parallel candidates at the same task, pick a base, graft the strongest parts of the losers into it… |
| `/automate-me` | Use for \"automate me\", \"create/update/refresh my -mode skill\", \"turn/capture my preferences or working… |
| `/benchmark-checklist` | Vet a perf measurement (limiter, tuning, limits, errors, repeatability, relevance, and whether the work… |
| `/blast-radius` | Find what a change could break somewhere else before it ships, beyond the diff, and prove the one fact it's… |
| `/bro` | Restate the last message in plain human language, with no jargon. |
| `/correct` | Find the mistakes agents keep repeating in this repo and make each one impossible. Try architecture first… |
| `/create-formal-verification-skill` | Generate a project-local skill that formally verifies the code where a bug costs the most and tests reach… |
| `/create-verification-skill` | Generate a project-local verification skill that drives your app the way a user does — any language… |
| `/figure-it-out` | Design an auditable playbook when no narrower one fits: a large migration, an ambitious multi-part change… |
| `/how` | Use for \"how does X work\", code walkthroughs before changing something, and placement / ownership /… |
| `/in-your-own-words` | Restate in your own words what you think the user's goals are and what problem they're trying to solve. Use… |
| `/interrogate` | Use for \"interrogate\", \"adversarial review\", \"multi-model review\", \"challenge this\", \"stress test… |
| `/ketchup-video` | Catch the user up like /ketchup, with a short subtitled video of slides for what happened and the waiting… |
| `/ketchup` | Catch the user up on what changed in this chat since their last message, in plain words and small visuals… |
| `/maintain-formal-verification-skill` | Bring a project's formal verification back in line with the code after the code changes: find the commits… |
| `/maintain-verification-skill` | Periodic pass that keeps a project's verification skill and feature map honest: parallel source readers per… |
| `/make-bot-ui` | Use when building a custom UI (page, dashboard, buttons) that should wake a Grok Bot over a webhook, when… |
| `/no-comments` | Spawn Comment Sicko, fix accepted findings, and offer encodings for claimed constraints. |
| `/no-prose` | Audit unstructured agent-facing prose, replace enforceable rules with code, types, lints, and tests, and… |
| `/poteto-help` | Guides users through pstack setup, /poteto-mode, and picking the skill, playbook, or principle for a task… |
| `/poteto-mode` | poteto's agent style for concise, detailed responses, deliberate subagents, unslopped prose, simple code… |
| `/principle-attack-the-premise` | Apply when two or more fixes that share one premise have failed the same gate. Write the premise down and… |
| `/principle-boundary-discipline` | Apply when wiring validation, error handling, or framework adapters. Concentrate guards at system boundaries… |
| `/principle-build-the-lever` | Apply to any non-trivial work, not just bulk work: edits, migrations, analyses, checks. Build the tool that… |
| `/principle-encode-lessons-in-structure` | Apply when you catch yourself writing the same instruction a second time, or notice a recurring correction… |
| `/principle-exhaust-the-design-space` | Apply when facing a novel UI interaction or architectural decision with no precedent in the codebase. Build… |
| `/principle-experience-first` | Apply when product, UX, or feature-scope tradeoffs come up. Choose user delight over implementation… |
| `/principle-explain-the-number` | Apply before you measure, and before you trust, report, or act on a number you measured: a speedup, a… |
| `/principle-fix-root-causes` | Apply when debugging. Trace each symptom back to the first place the system went wrong and fix it there. A… |
| `/principle-foundational-thinking` | Apply before writing logic: choosing core types and data structures, sequencing scaffold-vs-feature work… |
| `/principle-guard-the-context-window` | Apply when context is filling up: large outputs, long files, repeated reads, fan-out planning. Route bulk to… |
| `/principle-laziness-protocol` | Apply when refactoring, evaluating diff size, or tempted to add abstractions, layers, or signal threading… |
| `/principle-make-operations-idempotent` | Apply when designing commands, lifecycle steps, or processing loops that run amid crashes, restarts, and… |
| `/principle-migrate-callers-then-delete-legacy-apis` | Apply when introducing a new internal API while old callers still exist. Migrate callers and delete the old… |
| `/principle-minimize-reader-load` | Apply when reviewing or shaping code that's hard to trace. Count layers between question and answer, and… |
| `/principle-model-the-domain` | Apply when writing stateful logic, or when code branches a lot or repeats a shape assumption across files. |
| `/principle-never-block-on-the-human` | Apply when tempted to ask 'should I do X?' on reversible work. |
| `/principle-outcome-oriented-execution` | Apply during planned rewrites and migrations with explicit phase boundaries. Converge on the target… |
| `/principle-prove-it-works` | Apply after completing a task, before declaring done. Verify against the real artifact (run the feature… |

### kaankiziltug/logo-design-skill

A comprehensive logo-design skill for Claude, Gemini CLI, Codex and other AI agents: principles, process, SVG craft, testing tools and a 1,400+ logo…. [The version Fenvyr uses](https://github.com/kaankiziltug/logo-design-skill/tree/9e92d677c1c4b971c13f492d62d81a3de7d27442).

| Call | What it does |
|---|---|
| `/logo-design` | Professional logo and brand-mark design, from brief to production files. Guides discovery and the design… |

### ScrapeCreators/social-media-research-skills

AI agent skills for social media research. Outlier posts, comment mining, competitor teardowns, ad libraries & trends across TikTok, Instagram…. [The version Fenvyr uses](https://github.com/ScrapeCreators/social-media-research-skills/tree/20905eda7cf7f77c806479e74f0cc7f98be41258).

| Call | What it does |
|---|---|
| `/ad-library-teardown` | Use when the user wants to analyze active ads from Meta/Facebook, Google, or LinkedIn ad libraries; tear… |
| `/audience-research` | Use when the user wants to evaluate a creator, influencer, or brand audience using public profile signals… |
| `/comment-mining` | Use when the user wants to mine comments and replies for audience reactions, customer language, questions… |
| `/competitor-social-research` | Use when the user wants to research competitors' social media strategy, compare brands or creators, find… |
| `/content-repurposing` | Use when the user wants to turn public social videos, transcripts, posts, or creator research into reusable… |
| `/creator-profile-teardown` | Use when the user wants to analyze a creator, influencer, founder, or brand social account and understand… |
| `/influencer-prospecting` | Use when the user wants to find creators, influencers, affiliates, or social accounts in a niche for… |
| `/outlier-post-finder` | Use when the user wants to find posts, videos, reels, shorts, tweets, or social content that overperformed… |
| `/product-demand-research` | Use when the user wants to validate a product idea, find pain points, mine demand signals, discover… |
| `/scrapecreators-api` | Scrape and extract public data from 27+ social media platforms using the ScrapeCreators REST API. Covers… |
| `/social-listening-brief` | Use when the user wants a social listening report about what people are saying about a brand, person… |
| `/transcript-intelligence` | Use when the user wants to summarize, analyze, or repurpose transcripts from TikTok, Instagram, YouTube… |
| `/trend-discovery` | Use when the user wants to discover trending social topics, hashtags, sounds, posts, reels, shorts… |

### ykdojo/claude-code-tips

45+ tips for getting the most out of Claude Code, from basics to advanced - includes a custom status line script and Claude Code running itself in a…. [The version Fenvyr uses](https://github.com/ykdojo/claude-code-tips/tree/577ac89252195d61283b334c4b9d292b52c82203).

| Call | What it does |
|---|---|
| `/gha` | Analyze GitHub Actions failures and identify root causes |
| `/half-clone` | Clone the later half of the current conversation, discarding earlier context to reduce token usage while… |
| `/claude-code-tips:handoff` | Write or update a handoff document so the next agent with fresh context can continue this work. |
| `/hn-summarize` | Fetch and summarize Hacker News / hckrnews.com top stories, articles, and their comment threads. Use when… |
| `/private-github-search` | Full-text search across all of the user's GitHub repos (including private ones) using a local mirror and… |
| `/quarter-clone` | Clone the last quarter of the current conversation, discarding earlier context to reduce token usage while… |
| `/reddit-fetch` | Fetch content from Reddit via its JSON API using a browser session (DuckDuckGo-hop unlock). Use when… |
| `/review-claudemd` | Review recent conversations to find improvements for CLAUDE.md files. |
| `/version-check` | Recommend which Claude Code version to run, or whether to update. Use when asked which Claude Code version… |

### Ryze-AI-Adgent/marketing-engineering-skills

Claude skills for marketing: 49 free marketing skills for Claude Code and claude.ai (Google Ads, Meta Ads, SEO, AI visibility) + the Ryze Google Ads…. [The version Fenvyr uses](https://github.com/Ryze-AI-Adgent/marketing-engineering-skills/tree/43a58723149b858e93f0cf3d51f5e7731ddcf32f).

40 of its 54 skills can be called.

| Call | What it does |
|---|---|
| `/ab-test-analyzer` | Designs A/B tests before launch and judges them after, from baselines and per-arm results (Google Ads… |
| `/account-structure-review` | Reviews how a Google Ads or Meta account is split into campaigns, ad groups and ad sets, and says where to… |
| `/ad-copy-variant-generator` | Writes new Google responsive search ad assets and Meta ad copy from the patterns in an account's best… |
| `/ad-extension-audit` | Audits Google Ads assets (formerly ad extensions: sitelinks, callouts, structured snippets, images, business… |
| `/ad-spend-allocator` | Reallocates a fixed budget between campaigns inside one ad platform (Google Ads or Meta) using marginal… |
| `/agent-storefront-builder` | Makes an online store readable for AI shopping agents (ChatGPT, Claude, Meta Muse, Perplexity): checks what… |
| `/ai-visibility-audit` | Measures where a brand stands against named competitors in ChatGPT, Perplexity, Gemini, Claude and Google AI… |
| `/anomaly-detection` | Flags Google Ads and Meta campaigns whose latest day breaks from their own 14-day baseline on spend, CPC… |
| `/attribution-model-comparison` | Compares how much credit each campaign and channel gets under platform-reported attribution (Google Ads… |
| `/audience-overlap-analysis` | Measures overlap between Meta ad sets that still use manual audiences and prices what the overlap costs. Use… |
| `/bid-strategy-recommendations` | Recommends a Google Ads bid strategy and target for each campaign from campaign history, conversion volume… |
| `/brand-answer-monitoring` | Tracks on a fixed schedule what ChatGPT, Perplexity, Gemini, Claude and Google AI Overviews say about the… |
| `/budget-scenario-planner` | Models conversions, CPA and ROAS for one channel at 75%, 100%, 125%, 150% and 200% of its current budget… |
| `/campaign-naming-convention-builder` | Builds a filterable naming convention for campaigns, ad groups or ad sets and ads across Google Ads and Meta… |
| `/channel-mix-optimizer` | Recommends how to split a fixed total budget across channels (Google Search, Performance Max, Meta… |
| `/citation-source-gap-finder` | Finds the third-party pages that ChatGPT, Perplexity, Gemini, Claude and Google AI Overviews cite for… |
| `/client-report-narratives` | Writes the client-facing summary paragraph for a Google Ads and Meta report from the period's results… |
| `/competitor-creative-analysis` | Catalogues competitors' live Meta ads from the Meta Ad Library and finds the angles, formats and offers they… |
| `/competitor-teardown` | Tears down competitor websites (homepage, pricing and paid landing pages) on positioning, offer, proof… |
| `/content-aeo-optimizer` | Rewrites one page so ChatGPT, Perplexity, Gemini, Claude and Google AI Overviews can lift and cite it… |
| `/content-repurposer` | Turns one long piece (article, webinar transcript, report, podcast transcript) into a fixed set of channel… |
| `/conversion-path-analysis` | Maps the touchpoint sequences, path length and time to conversion from GA4 conversion path data, and… |
| `/cpa-diagnostics` | Explains a Google Ads and Meta CPA change between two periods by splitting CPA into CPM, CTR, CPC and… |
| `/creative-fatigue-detection` | Finds Meta ads that are wearing out, from an ad-level daily Ads Manager export, by comparing each ad to its… |
| `/customer-message-tester` | Tests an email, ad or landing page on an AI copy of the customer built only from real calls, reviews and… |
| `/day-hour-performance-breakdown` | Finds the days of week and hours of day where Google Ads and Meta convert well or badly, from day and hour… |
| `/device-performance-split` | Compares mobile, desktop and tablet performance per campaign on Google Ads and Meta from device-segmented… |
| `/e2e-seo-assistant` | Runs a full SEO pass on one site from Search Console, a crawl export and target keywords: technical health… |
| `/email-sequence-writer` | Writes a triggered email sequence (welcome, lead magnet, trial or demo nurture) with subject lines, preview… |
| `/frequency-cap-recommendations` | Finds the frequency at which extra Meta impressions stop paying back, from weekly ad set exports, and… |
| `/geo-performance-analysis` | Ranks the countries, regions, metros or cities in Google Ads and Meta by CPA or ROAS against the account's… |
| `/google-ads-audit` | Audits a whole Google Ads account (Search, Performance Max, Shopping) from standard Google Ads exports and… |
| `/icp-research-assistant` | Builds an ideal customer profile and up to three buyer personas from your own customer list, lost deals and… |
| `/keyword-cannibalization-check` | Finds where a Google Ads account competes with itself, from the search terms and keyword reports: duplicate… |
| `/landing-page-audit` | Audits a landing page against its ads, from the URL or screenshots, the ad copy, PageSpeed Insights and GA4… |
| `/linkedin-ads-audit` | Audits a LinkedIn Ads account from Campaign Manager exports, campaign performance plus the demographics… |
| `/linkedin-lead-magnet` | Plans and writes a LinkedIn lead magnet post, the resource behind it, the delivery messages and the lead… |
| `/meta-ads-audit` | Audits a Meta (Facebook and Instagram) ads account from Ads Manager and Events Manager exports. Use when… |
| `/microsoft-ads-search-audit` | Audits a Microsoft Advertising (Bing Ads) search account from Reports-tab exports. Use when asked to audit… |
| `/pacing-monitor` | Projects month-end spend for each Google Ads and Meta campaign from month-to-date daily spend and the… |

### diet103/claude-code-infrastructure-showcase

Examples of my Claude Code infrastructure with skill auto-activation, hooks, and agents. [The version Fenvyr uses](https://github.com/diet103/claude-code-infrastructure-showcase/tree/07f75ce3c301259e857343596e7883b8ce5a9f50).

| Call | What it does |
|---|---|
| `/backend-dev-guidelines` | Comprehensive backend development guide for Node.js/Express/TypeScript microservices. Use when creating… |
| `/error-tracking` | Add Sentry v8 error tracking and performance monitoring to your services. Use this skill when adding error… |
| `/frontend-dev-guidelines` | Frontend development guidelines for React/TypeScript applications. Modern patterns including Suspense, lazy… |
| `/skill-developer` | Create and manage Claude Code skills following Anthropic best practices. Use when creating new skills… |
| `/source-command-verify-setup` | Run the infrastructure health check and fix anything that fails |

### sergebulaev/linkedin-skills

Claude skills for LinkedIn. 12 Claude Code and Codex skills that write human-sounding LinkedIn posts, craft comments that get noticed, analyze your…. [The version Fenvyr uses](https://github.com/sergebulaev/linkedin-skills/tree/690673a8f3a35af334ce5b816dce40d533bad9fe).

| Call | What it does |
|---|---|
| `/linkedin-marketing` | Plan, draft, audit, and publish LinkedIn posts and comments. Use when the user wants to write a viral… |
| `/linkedin-comment-drafter` | Draft a LinkedIn comment on someone else's post from its URL, or reshare (repost) it to your feed with… |
| `/linkedin-content-planner` | Generate a 7-day LinkedIn content plan from a theme, audience, and pillars. Produces per-day post pillar… |
| `/linkedin-employee-advocacy` | Stand up and run a LinkedIn employee advocacy program for a marketing or sales team. Covers 14-day launch… |
| `/linkedin-engager-analytics` | Pull the people who liked or commented on any LinkedIn post and segment them by ICP fit (peer / aspirational… |
| `/linkedin-hook-extractor` | Reverse-engineer the hook formula from a viral LinkedIn post URL. Returns which of the 20 canonical 2026… |
| `/linkedin-humanizer` | Remove AI tells from LinkedIn posts/comments: AI vocab density, reveal bridges, staccato, stacked triads… |
| `/linkedin-interviewer` | Interview the user for the raw material their posts are made of. Builds a lasting Story Bank of roles… |
| `/linkedin-post-writer` | Draft a new LinkedIn post from a topic, notes or a transcript with one of 20 2026 hook formulas plus founder… |
| `/linkedin-profile-optimizer` | Audit and rewrite a LinkedIn profile end-to-end for 2026: headline, About 7-step, Featured, banner, photo… |
| `/linkedin-reply-handler` | Draft a reply to one LinkedIn comment from its URL, or sweep a whole thread from just the post URL and draft… |
| `/linkedin-repurposer` | Repurpose existing content into a native LinkedIn post. Take a tweet, thread, YouTube video, blog, or… |
| `/linkedin-thread-monitor` | Track which of your LinkedIn comments earned author replies. Flags the 6-24h warm-reply window where thread… |

### revfactory/harness

A meta-skill that designs domain-specific agent teams, defines specialized agents, and generates the skills they use. [The version Fenvyr uses](https://github.com/revfactory/harness/tree/3d02ed34bc0b8bbabd7d75c07a82e4dbbd8f5ef0).

| Call | What it does |
|---|---|
| `/evolve` | 기존 Claude Code 하네스의 실행 경험을 회고하고, 요청받은 피드백을 기존 역할·스킬·검증 규칙에 반영해 수정 전후를 비교한다. '하네스 회고', '하네스 레슨 정리', '반복되는 문제를… |
| `/harness` | Claude Code 프로젝트의 하네스와 에이전트 팀을 설계·구축·확장·점검한다. '하네스 구성해줘', '하네스 설계', '에이전트 팀 만들어줘', 'QA 담당 추가', '하네스 현황·감사·개선… |

### Master-cai/Research-Paper-Writing-Skills

Skill package for ML/CV/NLP paper writing, curated and adapted from Prof. Peng Sida's open notes for Codex, Claude Code, and Gemini. [The version Fenvyr uses](https://github.com/Master-cai/Research-Paper-Writing-Skills/tree/77e7c2c1ba06f7d71844873147665437a03aac1b).

| Call | What it does |
|---|---|
| `/research-paper-writing` | Improve academic paper writing quality for ML/CV/NLP-style papers with clear section structure, paragraph… |

### trailofbits/skills

Trail of Bits skills for security research, vulnerability detection, and audit workflows. [The version Fenvyr uses](https://github.com/trailofbits/skills/tree/c8b882174a4a67ef0ff56ea9eb1f02fd62e764e5).

40 of its 98 skills can be called.

| Call | What it does |
|---|---|
| `/agentic-actions-auditor` | Audits GitHub Actions workflows for security vulnerabilities in AI agent integrations including Claude Code… |
| `/audit-context-building` | Understand a codebase before looking for bugs in it - what each function assumes, what it guarantees, and… |
| `/algorand-vulnerability-scanner` | Scans Algorand smart contracts for 11 common vulnerabilities including rekeying attacks, unchecked… |
| `/audit-prep-assistant` | Prepares codebases for security review using Trail of Bits' checklist. Helps set review goals, runs static… |
| `/cairo-vulnerability-scanner` | Scans Cairo/StarkNet smart contracts for 6 critical vulnerabilities including felt252 arithmetic overflow… |
| `/code-maturity-assessor` | Systematic code maturity assessment using Trail of Bits' 9-category framework. Analyzes codebase for… |
| `/cosmos-vulnerability-scanner` | Scans Cosmos SDK blockchain modules and CosmWasm contracts for consensus-critical vulnerabilities — chain… |
| `/guidelines-advisor` | Smart contract development advisor based on Trail of Bits' best practices. Analyzes codebase to generate… |
| `/secure-workflow-guide` | Guides through Trail of Bits' 5-step secure development workflow. Runs Slither scans, checks special… |
| `/solana-vulnerability-scanner` | Scans Solana programs for 6 critical vulnerabilities including arbitrary CPI, improper PDA validation… |
| `/substrate-vulnerability-scanner` | Scans Substrate/Polkadot pallets for 7 critical vulnerabilities including arithmetic overflow, panic DoS… |
| `/token-integration-analyzer` | Token integration and implementation analyzer based on Trail of Bits' token integration checklist. Analyzes… |
| `/ton-vulnerability-scanner` | Scans TON (The Open Network) smart contracts for 3 critical vulnerabilities including integer-as-boolean… |
| `/burpsuite-project-parser` | Searches and explores Burp Suite project files (.burp) from the command line. Use when searching response… |
| `/c-review` | Performs comprehensive C/C++ security review for memory corruption, integer overflows, race conditions, and… |
| `/chrome-mcp-troubleshooting` | Diagnose and fix Claude in Chrome MCP extension connectivity issues. Use when mcp__claude-in-chrome__* tools… |
| `/code-improver` | Runs an autonomous review-and-fix improvement loop over any code target — a skill, plugin, module, or… |
| `/pr-improver` | Runs an autonomous review-and-fix improvement loop over the current branch's changes until a PR review comes… |
| `/skill-improver` | Runs an autonomous review-and-fix improvement loop over a Claude Code skill until a review comes back clean… |
| `/constant-time-analysis` | Detects timing side-channel vulnerabilities in cryptographic code. Use when implementing or reviewing crypto… |
| `/interpreting-culture-index` | Interprets Culture Index (CI) surveys, behavioral profiles, and personality assessment data. Supports… |
| `/cvss-scoring` | Produces CVSS v4.0 vector strings from plain-text vulnerability descriptions by systematically evaluating… |
| `/devcontainer-setup` | Creates devcontainers with Claude Code, language-specific tooling (Python/Node/Rust/Go), and persistent… |
| `/differential-review` | Performs security-focused differential review of code changes. Adapts analysis depth to codebase size, uses… |
| `/dimensional-analysis` | Audits code for unit and decimal-scaling bugs and annotates it with dimensional comments recording the units… |
| `/dwarf-expert` | Analyzes DWARF debug information in compiled binaries. Use when inspecting .debug_* sections, DIE trees, or… |
| `/entry-point-analyzer` | Analyzes smart contract codebases to identify state-changing entry points for security auditing. Detects… |
| `/firebase-apk-scanner` | Scans Android APKs for Firebase security misconfigurations including open databases, storage buckets… |
| `/fp-check` | Systematically verifies suspected security bugs to eliminate false positives, producing a TRUE POSITIVE or… |
| `/gh-cli` | Enforces authenticated gh CLI workflows over unauthenticated curl, WebFetch, and MCP fetch patterns. Use… |
| `/github-triage` | Triages a repository's open GitHub issues and pull requests via the gh CLI. Optionally reviews and merges… |
| `/goal-prompt` | Drafts copy-paste-ready /goal commands for goal mode in Claude Code and Codex. Use when the user asks to… |
| `/let-fate-decide` | Draws the 12 Houses of the Zodiac Tarot spread to inject entropy into planning when prompts are vague… |
| `/migrate-orjson-to-meteorjson` | Migrates direct Python uses of orjson to meteorjson and identifies packages that still require orjson. Use… |
| `/modern-cpp` | Guides C++ code toward modern idioms (C++20/23/26). Use when writing new C++ code, modernizing legacy… |
| `/modern-python` | Configures Python projects with modern tooling (uv, ruff, ty). Use when creating projects, writing… |
| `/mutation-testing` | Configures mewt or muton campaigns, analyzes surviving mutants, and investigates bugs exposed by testing… |
| `/open-sourcing` | This skill should be used when the user asks to "open source this project", "prepare this repository for… |
| `/implement-patch` | Use when a confirmed local bug needs an invariant-level fix, variant search, tests, and one local commit. |
| `/patching-bugs` | Use when a known bug or falsifiable bug hypothesis in a local codebase needs a patch commit and reviewable… |

### google-gemini/gemini-skills

Skills for the Gemini API, SDK and model/agent interactions. [The version Fenvyr uses](https://github.com/google-gemini/gemini-skills/tree/f4f25e3c8b55af599231b0a00f97dfd56d031cb2).

| Call | What it does |
|---|---|
| `/gemini-api-cli` | Call the Gemini API from the shell with gemini-api. Use for media generation (images, TTS, music, video)… |
| `/gemini-api-dev` | Use this skill when writing code that calls the Gemini API for text generation, multi-turn chat, multimodal… |
| `/gemini-embeddings-rag` | Use this skill when building retrieval-augmented generation (RAG) with the Gemini API: generating and… |
| `/gemini-live-api-dev` | Use this skill when building real-time, bidirectional audio/video streaming applications with Gemini Live 1… |
| `/gemini-omni-flash-api` | Use this skill for generative video editing, text-to-video, image- and video-referenced video generation… |
| `/genie-4-live-world` | Use this skill when building real-time interactive world generation and simulation apps with Genie 4… |

### automazeio/ccpm

Project management skill system for Agents that uses GitHub Issues and Git worktrees for parallel agent execution. [The version Fenvyr uses](https://github.com/automazeio/ccpm/tree/0bcfabb516913b6d484f20a8c9e449fae8e0c0ee).

| Call | What it does |
|---|---|
| `/ccpm` | CCPM - spec-driven project management: PRD → Epic → GitHub Issues → parallel agents → shipped code. Use this… |

### deanpeters/Product-Manager-Skills

Product Management skills framework built on battle-tested methods for Claude Code, Cowork, Codex, and AI agents. [The version Fenvyr uses](https://github.com/deanpeters/Product-Manager-Skills/tree/222e27f4101d38146583874a92720593679dd809).

40 of its 97 skills can be called.

| Call | What it does |
|---|---|
| `/acquisition-channel-advisor` | Evaluate acquisition channels using unit economics, customer quality, and scalability. Use when deciding… |
| `/activation-design` | Define the moment a new customer first gets real value, then design the shortest path to it. Use when trials… |
| `/agent-orchestration-advisor` | Design multi-agent AI workflows with clear boundaries, handoffs, and monitoring. Use when a complex PM task… |
| `/ai-shaped-readiness-advisor` | Assess whether your product work is AI-first or AI-shaped. Use when evaluating AI maturity and choosing the… |
| `/altitude-horizon-framework` | Understand the PM-to-Director transition through altitude and horizon thinking. Use when diagnosing scope… |
| `/ansoff-matrix` | Map evidence-backed growth options across the Ansoff Matrix with risk-rated sequencing. Use when the… |
| `/assumption-mapping` | List the assumptions behind an idea and rank them by importance and evidence. Use when a plan feels solid… |
| `/autonomous-investigation` | The protocol behind every investigation skill. Use when AI research must proceed without you: search-plan… |
| `/backlog-refinement-advisor` | Get backlog items ready for planning: understood, small, testable. Use when planning stalls on unclear… |
| `/battle-card-builder` | Research and draft a competitive battle card from public evidence — every claim labeled and sourced. Use… |
| `/business-health-diagnostic` | Diagnose SaaS business health across growth, retention, efficiency, and capital. Use when preparing a… |
| `/buying-journey-enablement` | Map how a buying group buys, then assign the enablement asset for each stage and role, for direct sales and… |
| `/company-intel` | Research a company, industry, or competitor set using web search and seven analytical lenses. Use when you… |
| `/company-research` | Create a company research brief with executive quotes, product strategy, and org context. Use when preparing… |
| `/competitive-analysis-process` | Orchestrate a complete competitive analysis across six steps, from landscape to strategic direction. Use… |
| `/competitive-intel-watch` | Scheduled delta monitoring against a prior competitive snapshot. Use when tracking competitors on a cadence… |
| `/competitive-matrix` | Place your product and the persona's real alternatives on a benefit vs. differentiation 2x2. Use when you… |
| `/competitive-research-snapshot` | Research a competitive landscape with cited snapshots, a comparison matrix, and so-what implications. Use… |
| `/context-engineering-advisor` | Diagnose context stuffing vs. context engineering. Use when an AI workflow feels bloated, brittle, or hard… |
| `/product-manager-skills:customer-journey-map` | Create a customer journey map across stages, touchpoints, actions, emotions, and metrics. Use when… |
| `/customer-journey-mapping-workshop` | Run a customer journey mapping workshop with adaptive questions and outputs. Use when you need to map… |
| `/decision-rights-matrix` | Define who decides, who is consulted, and who is told for key product decisions, with one accountable person… |
| `/derisk-measurement-advisor` | Identify what to measure, test, or track to de-risk a product or AI idea. Use when stress-testing an idea… |
| `/director-readiness-advisor` | Guide the PM-to-Director transition across preparing, interviewing, landing, and recalibrating. Use when… |
| `/discovery-habits-advisor` | Set up a steady rhythm of customer contact that feeds decisions. Use when discovery happens in bursts, or… |
| `/discovery-interview-prep` | Plan customer discovery interviews with the right goal, segment, constraints, and method. Use when preparing… |
| `/discovery-process` | Run a full discovery cycle from problem hypothesis to validated solution. Use when a team needs a structured… |
| `/eol-checklist` | Build a phase-gated EOL checklist sized to the sunset, with a named owner on every item. Use when the… |
| `/eol-internal-enablement` | Build the support FAQ, sales talking points, and objection handling teams need before an EOL announcement… |
| `/eol-message` | Write a right-sized EOL announcement — brief notice through full phased comms — with rationale, customer… |
| `/eol-process` | Run a product sunset end to end — decide, align, plan, prepare, announce, close. Use when you need the whole… |
| `/eol-readiness-advisor` | Run a go/no-go assessment for retiring a product or feature, then right-size the effort. Use when someone… |
| `/eol-stakeholder-sequence` | Plan who to talk to about a sunset, in what order, and what each conversation must cover. Use when an EOL… |
| `/epic-breakdown-advisor` | Break down epics into user stories with Humanizing Work split patterns. Use when a backlog item is too large… |
| `/epic-hypothesis` | Frame an epic as a testable hypothesis with target user, expected outcome, and validation method. Use when… |
| `/executive-onboarding-playbook` | Plan a VP or CPO 30-60-90 day diagnostic onboarding path. Use when entering a new executive product role and… |
| `/feature-investment-advisor` | Evaluate feature investments using revenue impact, cost structure, ROI, and strategy. Use when deciding… |
| `/finance-based-pricing-advisor` | Evaluate pricing changes using ARPU, conversion, churn risk, NRR, and payback. Use when deciding whether a… |
| `/finance-metrics-quickref` | Look up SaaS finance metrics, formulas, and benchmarks fast. Use when you need a quick metric definition… |
| `/incoming-request-advisor` | Decode an incoming message into a structured breakdown separating the literal ask from the job-to-be-done… |

### AIScientists-Dev/academic-humanizer

Strip AI-writing tells from papers and grant proposals (NSF/NIH), while keeping scholarly voice and tying claims to evidence. A skill for Claude…. [The version Fenvyr uses](https://github.com/AIScientists-Dev/academic-humanizer/tree/63e1582601e48ca227b47be447007ad321dd85e4).

| Call | What it does |
|---|---|
| `/academic-humanizer` | Improve the clarity and voice of AI-assisted academic writing (papers, theses, rebuttals) and funding… |

### htdt/godogen

Skills for Claude Code, Codex and Antigravity to build games, and anything else a game engine renders well. [The version Fenvyr uses](https://github.com/htdt/godogen/tree/07eaa1d11e82dc15bfdee1fcda994ec09cb6d965).

| Call | What it does |
|---|---|
| `/asset-gen` | Generate assets for a game, a video or any other project: images, transparent sprites and animated GIF… |
| `/engine-guide` | Building on Godot 4 (C# or GDScript), Bevy, Babylon.js, three.js or HTML: which to choose, installing its… |

## Add a repository

Add a line to [`skills/repos.txt`](../skills/repos.txt), run `python scripts/build_skills.py`, and send a pull request. The script reads every skill, leaves out those without a description or with hidden characters, and writes this page.
