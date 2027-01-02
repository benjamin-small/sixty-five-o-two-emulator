# Spec Delta

## Purpose

Defines how people find, take and leave lessons on the web page, and what happens when they do something else.

## ADDED Requirements

### Requirement: Finding a lesson
Every view SHALL offer a list of lessons, in the order to take them, each with what it is about, about how long it takes, and whether it was finished in this browser. The page SHALL still open on a running game, and SHALL NOT offer lessons unasked.

#### Scenario: First visit
- **WHEN** someone opens the page
- **THEN** a game is playing, and one button leads to the lessons

#### Scenario: Finished before
- **WHEN** someone finishes a lesson and comes back the next day
- **THEN** the list says that they finished it, and they can clear that

### Requirement: One step at a time
A lesson SHALL show one step: what to do, and once it is done, what happened. It SHALL say when a step is done, and SHALL wait for the reader before going on. Going on SHALL be possible without doing the step.

#### Scenario: Doing a step
- **WHEN** a step asks someone to pause, and they do
- **THEN** the lesson says that it is done and explains what they see, and stays there until they choose the next step

#### Scenario: Skipping
- **WHEN** someone goes to the next step without doing this one
- **THEN** the next step is shown, with a way to set it up

#### Scenario: Reading ahead to the end
- **WHEN** someone goes through all the steps and does none of them
- **THEN** no step says that it is done, and the lesson isn't marked as finished

### Requirement: Pointing at things
A lesson SHALL be able to bring something on the page into view and mark it, and to show a routine or variable by name. It SHALL work in every view and at every size, without covering what it points to.

#### Scenario: Behind a tab
- **WHEN** a step is about something that isn't in view
- **THEN** it comes into view and is marked, and the machine carries on as it was

#### Scenario: A name in the text
- **WHEN** someone chooses the name of a routine in a lesson's text
- **THEN** the code shows that routine

### Requirement: Help for someone who is stuck
A step SHALL offer its hints one at a time, only when asked, and then offer to do the step for them.

#### Scenario: Show me
- **WHEN** someone has seen every hint and asks the lesson to do the step
- **THEN** it is done on the page in front of them, and the lesson explains what happened

### Requirement: Wandering off
A lesson SHALL NOT keep anyone from using the page. While it is open, people SHALL be able to set up the step again, whatever they have done to the machine or the program.

#### Scenario: Broken
- **WHEN** someone in a lesson overwrites the game's code and it locks up, then sets the step up again
- **THEN** the game runs, and the step can be done

#### Scenario: Another program
- **WHEN** someone in a lesson opens another program
- **THEN** it runs, and the lesson says which one it needs and offers to go back to it

#### Scenario: Looking back
- **WHEN** someone goes back to the lesson's previous step
- **THEN** they see its text, and the machine stays as it is

### Requirement: Links and reloading
The page's address SHALL name the lesson and the step. Opening it SHALL set up that step. Addresses without a lesson SHALL work as before.

#### Scenario: Reloading in the middle
- **WHEN** someone reloads the page at the fourth step
- **THEN** the fourth step opens, with the machine ready for it

#### Scenario: A lesson that doesn't exist
- **WHEN** someone opens an address with a lesson the page doesn't have
- **THEN** the page opens as usual

### Requirement: Saved games are left alone
Taking a lesson SHALL NOT change what a cartridge's battery has kept for someone.

#### Scenario: Seeds already found
- **WHEN** someone with a saved game in Deep Roots takes its lesson, and later opens Deep Roots
- **THEN** their game is as they left it

### Requirement: Lessons for everyone
A lesson SHALL work by keyboard, by touch and with a screen reader. It SHALL NOT move the focus by itself, SHALL announce when a step is done, and SHALL NOT mark things only by color. When less motion is asked for, nothing SHALL slide or blink. On a phone, the lesson's text SHALL be at most one touch away.

#### Scenario: Typing in a game
- **WHEN** a step is done while the screen has the focus
- **THEN** the screen keeps the focus, and a screen reader says that the step is done

#### Scenario: On a phone
- **WHEN** a lesson points to something further down at 375 pixels wide
- **THEN** the page goes there, and one touch leads back to the text

#### Scenario: Only a keyboard
- **WHEN** someone takes the first lesson with only a keyboard
- **THEN** they can finish it
