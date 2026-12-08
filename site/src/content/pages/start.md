---
title: Quick start
description: One line for your coding agent, which sets a drive of crew's up on your Apple silicon Mac; the steps it takes, with what it asks of you at each; and your drive's first planning cycle.
---

Give your coding agent one line, and it sets a drive of crew's up on your Mac. It installs Nix and the family's tools, writes the Mac's own flake, makes the drive's state repository and starts the drive's agents. Later, the same agent changes an account or takes a new release by changing that flake. It adds a repository there too, unless your Mac is connected to a Boomdrive Cloud account, whose page keeps the drive's repositories.

Bring an Apple silicon Mac, a [GitHub account](https://github.com/signup) and [Claude Code](https://docs.claude.com/en/docs/claude-code/setup). Paste the line below into Claude Code. Your agent asks you only for your Mac's password, your sign-ins, a Claude plan where you have none, and your choices.

## What your agent does

1. Checks that your Mac is an Apple silicon Mac.
2. Installs Nix and the family's tools. **It asks for your Mac's password**, in macOS's own dialog.
3. Where your line came from your Boomdrive Cloud account's first run, connects your Mac to that account with the line's code. The drive and its repositories come from the account.
4. Starts your Mac's own flake from crew's template, at crew's newest release, in a git repository of its own, so you can see and undo each change.
5. Signs you in to GitHub. **You enter the code it gives you** on GitHub's page.
6. **Asks your choices**, with a proposal for each: the drive's state repository, your Claude account's name and the host that review links open on. On a Mac connected from the first run, it asks for no repositories and no drive's name, which your account's page keeps. On any other Mac, you also choose the repositories the drive works on and the drive's name.
7. Makes the drive's state repository on GitHub, private.
8. Writes your choices into the flake.
9. Switches your Mac to the flake. **It asks for your Mac's password** again. A first switch can take many minutes.
10. Takes the install's copy of the tools out of your profile, so every tool you run is the flake's.
11. Signs you in to Pending You and Claude Code. **You finish each sign-in in your browser**, and **choose a Claude plan** where you have none.
12. Starts the drive and its agents, and tells you where the drive's console is.

Where your Mac has a nix-darwin flake already, your agent asks where it is and adds crew to it, making no second flake.

## Your first planning cycle

1. Open the drive's console where your agent said: the herdr session named for the drive, its console workspace. The agent there is your one door to the drive.
2. Tell it what you want built, in your own words. It carries your words to the drive's planner, and a question of how something should behave to the drive's design agent.
3. The planner proposes a bolt: the units it would build, each one reviewable change, in order. Its proposal comes to you as a card in Pending You. Approve it, or say what to change.
4. Your approval starts the bolt. Each unit is built in a worktree of its own and lands on the bolt's line once its checks pass.
5. The drive's reviewer sums up each batch of built units for you on a card. Say the batch is fine, or give your notes, which go to the planner.
6. Once every unit has landed and the bolt's checks pass, the bolt lands on your repository's main branch. Ask the console at any time where your work stands.
