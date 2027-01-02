# Spec Delta

## Purpose

Defines which system software and games ship with the project, and what must be true for them to be published legally.

## ADDED Requirements

### Requirement: Publishable contents only
Every bundled file SHALL have a license that allows publishing it, stated beside the file with where it came from. Commodore's ROMs and commercial games SHALL NOT be bundled.

#### Scenario: Checking a bundled file
- **WHEN** someone looks at any bundled ROM or game
- **THEN** they find its license, its author and its exact source next to it

#### Scenario: Unmodified system ROMs
- **WHEN** the bundled system ROMs are compared with the published originals
- **THEN** their checksums match

### Requirement: Available to apps
Apps SHALL be able to list the bundled programs by name with a short description, and load any of them without reading files.

#### Scenario: Building a picker
- **WHEN** an app asks for the bundled programs
- **THEN** Pellet Eater is listed with its name, description and contents

### Requirement: Games match their source
Each bundled game SHALL be reproducible from the source in this repository.

#### Scenario: Rebuilding
- **WHEN** CI assembles a game from source
- **THEN** the result is identical to the bundled file

### Requirement: Labels for the debugger
Each bundled game SHALL come with the names of its routines and variables and their addresses.

#### Scenario: Naming an address
- **WHEN** an app looks up the address of one of Pellet Eater's routines
- **THEN** it gets the routine's name from the source
