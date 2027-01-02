# Spec Delta

## Purpose

Defines what a lesson is, how a step knows that someone did what it asks, and what any app needs to offer lessons of its own or ours.

## ADDED Requirements

### Requirement: A lesson is a file people can read
A lesson SHALL be one text file with a title, the program it uses, and steps in order. Each step SHALL have what to do, how to know that it was done, the commands that do it, and what to say afterwards. It SHALL read well as an ordinary document, without an app.

#### Scenario: Reading one on GitHub
- **WHEN** someone opens a lesson's file on GitHub
- **THEN** they can follow what it says from top to bottom

#### Scenario: A mistake in the file
- **WHEN** an app reads a lesson with a check that doesn't exist
- **THEN** it gets an error that says which line and what is wrong

### Requirement: Knowing that a step was done
A step SHALL be judged from the machine, its debugger, and whether the app says it is running and how fast. It SHALL NOT matter which button, key or command someone used. Once done, a step SHALL stay done.

#### Scenario: Another way to do it
- **WHEN** a step asks for a breakpoint and someone sets it in the console, not beside the code
- **THEN** the step is done

#### Scenario: Something changes afterwards
- **WHEN** a step asks someone to pause, they do, and then they resume
- **THEN** the step is still done

### Requirement: Telling a person's change from the program's
A step SHALL be able to ask for a change made from outside the program, and SHALL NOT be done if the program makes the same change by itself.

#### Scenario: The hamster gets there first
- **WHEN** a step asks for 8 in `cheeks` and the hamster picks up its eighth pellet
- **THEN** the step isn't done

#### Scenario: Someone types it
- **WHEN** someone puts 8 in `cheeks` while the game runs
- **THEN** the step is done

### Requirement: Names, not addresses
A lesson SHALL refer to places in a program by the names its author gave them.

#### Scenario: A game is rebuilt
- **WHEN** a change to a game moves its routines and variables
- **THEN** its lessons work without being changed

### Requirement: Any step can be set up
An app SHALL be able to bring a machine to the start of any step, from the lesson's file and the program alone. Doing so twice SHALL give the same state.

#### Scenario: Starting in the middle
- **WHEN** an app sets up the fourth step of a lesson
- **THEN** the machine is as it would be after someone did the first three

### Requirement: Our lessons are played by tests
Every lesson in the project SHALL be tested on the program it uses. A test SHALL fail if a step can't be done, is done before anyone does it, or names something that the program, the console or the page doesn't have.

#### Scenario: A routine gets another name
- **WHEN** a routine that a lesson mentions is renamed in the game's source
- **THEN** a test fails, and says which lesson and which name

### Requirement: Lessons in other apps
Lessons SHALL be in the library. An app SHALL be able to use ours, read its own, and judge steps on any machine, without the bundled programs.

#### Scenario: A lesson about someone's own program
- **WHEN** an app reads a lesson of its own, for a program of its own, and supplies the names
- **THEN** steps are judged as they are for ours
