# Messy Bun design contract

**The Page.** The window reads like a written page. The question is the headline, the answer is serif body text, and a proposed change sits under it with the decision in the right margin. Choices are a sentence with underlined words, not boxes. Chosen by the owner on 2026-12-14 (`.impeccable/mocks/round2/1.png`). It replaces Night Review.

Audience: developers and non-technical users. Plain words, one obvious next step.

## Logo
Supplied artwork, background removed (`desktop/public/mark.png`). Do not redraw, recolour or distort it.

## Colour (dark only)
Violet graphite surfaces; colour comes only from the logo, and each logo colour has one job (owner request 2026-12-14).

| Token | Hex | Use |
|---|---|---|
| bg | `#141318` | window |
| panel | `#1A1920` | inputs and dialogs |
| raise | `#24222C` | selected and hover |
| well | `#0F0E12` | sidebar, title bar, code |
| line / edge | `#322F3C` / `#625D72` | dividers / control borders |
| text / muted | `#E9E7EE` / `#A9A5B6` | copy |
| accent (logo blue) | `#2F6BD0`, hover `#285CB5`, white text | the one primary action |
| focus (logo blue) | `#74A6FF` | focus ring, caret, progress |
| wait (logo violet) | `#B9A2F5` | something is waiting for you |
| add (logo jade) | `#62D3AC` on `#11261F` | added lines |
| del (logo terracotta) | `#F4A085` on `#2D1A18` | removed lines, errors |

Fills are the logo hues deepened or lightened until text passes 4.5:1 and borders and focus pass 3:1. No gradients or glows.

## Words
Plain talk, the way a person would say it. No colons and no dashes in interface text (owner rule 2026-12-14). A hyphen only where a word needs it. No slogans or filler. Times, file names and addresses keep their own punctuation.

## Identifying providers
In words, never with a dot, square, shape or chip beside a label (owner ruling 2026-12-14; this overrides the dots in mockup b). Provider name in 600 or 500, account name after it in muted text: sidebar (two columns), answer byline ("Claude Code, Main account"), composer picker ("Claude Code, Main"), accounts page (two lines).

## Type
Sitka (ships with Windows) for what people read and write: chat titles, questions 26px, answers 16px, the new chat question up to 38px. Sized for 150% Windows scaling. IBM Plex Sans (self-hosted) and Segoe UI for controls and notes. Code: Cascadia Mono.

## Layout
Own 40px title bar. 248px sidebar with no boxes: New chat, Search, chats under italic folder names, accounts at the bottom. One reading column up to 680px. Usage limits are bars with the percent and reset time in words: blue, violet from 75%, terracotta from 90%. From 860px of column space the decision stands in a margin beside the change, level with its last line; narrower, it follows the change. Below 700px everything stacks, the page scrolls and follows a streaming answer, and the composer sticks to the bottom with its choices on one sideways line.
