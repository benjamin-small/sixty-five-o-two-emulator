# Spec Delta

## ADDED Requirements

### Requirement: More than one game
Every bundled game SHALL be listed with its name and a short description, and SHALL come with a few debugger commands worth trying in it. Turnip Patrol SHALL be listed first, as the web page opens on it.

#### Scenario: Choosing a game
- **WHEN** someone opens the web page's list of programs
- **THEN** Pellet Eater and Turnip Patrol are both there, and choosing either starts it

#### Scenario: Link to a game
- **WHEN** someone opens an address ending `#view=split&program=turnip-patrol`
- **THEN** the page opens in the Split view with Turnip Patrol running
