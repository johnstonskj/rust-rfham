# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with
code in this repository.

**rust-rfham** is a Cargo workspace of ham radio libraries and tools for Rust.
The project uses [mise](https://mise.jdx.dev/) for tool version management and
[bacon](https://dystroy.org/bacon/) for watch-based development.

## Crate Dependencies

<!-- markdownlint-disable MD013 -->
|            | antennas | bands | cli | config | core | geo | iri | itu | maidenhead | markdown | rfham | rigs | services |
|------------|:--------:|:-----:|:---:|:------:|:----:|:---:|:---:|:---:|:----------:|:--------:|:-----:|:----:|:--------:|
| antennas   | X        |       |     |        |      |     |     |     |            |          |       |      |          |
| bands      |          | X     |     |        | Y    |     |     | Y   |            | Y        |       |      |          |
| cli        | Y        | Y     | X   | Y      | Y    | Y   |     | Y   | Y          | Y        |       | Y    | Y        |
| config     |          | Y     |     | X      | Y    | Y   |     | Y   | Y          | Y        |       |      |          |
| core       |          |       |     |        | X    |     |     |     |            |          |       |      |          |
| geo        |          |       |     |        | Y    | X   |     |     |            |          |       |      |          |
| iri        |          |       |     |        |      |     | X   |     |            |          |       |      |          |
| itu        |          |       |     |        | Y    |     |     | X   |            | Y        |       |      |          |
| maidenhead |          |       |     |        | Y    | Y   |     |     | X          |          |       |      |          |
| markdown   |          |       |     |        |      |     |     |     |            | X        |       |      |          |
| qsolog     |          | Y     |     | Y      | Y    |     |     | Y   | Y          |          |       |      |          |
| rfham      | Y        | Y     |     | Y      | Y    | Y   |     | Y   | Y          | Y        | X     |      |          |
| rigs       |          |       |     | Y      | Y    |     | Y   | Y   |            |          |       | X    |          |
| services   |          |       |     | Y      | Y    | Y   |     |     | Y          |          |       |      | X        |
<!-- markdownlint-enable MD013 -->

## Skills

Ensure the skill `better-rust` is consulted for not just porogramming details but
repository layout, configuration, and tool usage.

## Work Tracking

The extension `rfham-work-tracker`

call add_task when they find work outside their scope, to use break_down_task before starting large items, and to use assign_task so each agent claims its own task. For parallel work, start each agent with a prompt like "take T-5 and set it to in_progress", which keeps agents from duplicating effort.
