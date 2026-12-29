; Everything the game remembers.

SPRITES = $0200                 ; 64 sprites of 4 bytes, copied to the video chip

.segment "ZEROPAGE"
frame:          .res 1          ; Counts pictures, and starts over after 255
showing:        .res 1          ; 0 while everything is being drawn in the dark
mode:           .res 1          ; One of the modes below
buttons:        .res 1          ; Held down now
pressed:        .res 1          ; Held down now, but not in the last turn

part:           .res 1          ; The part of the picture that comes next
sky_row:        .res 1          ; The row of the sky to send next

position:       .res 2          ; How far along the line, in pixels
position_part:  .res 1          ; and 256ths of one
speed_part:     .res 1          ; 256ths of a pixel each turn
speed:          .res 1          ; and whole ones

next_stop:      .res 1          ; The station the train will come to next
doors:          .res 1          ; 1 while they are open
door_clock:     .res 1          ; How long they have been, in turns
minutes:        .res 1          ; Since ten o'clock
second:         .res 1          ; Counts 60 turns to a minute
riders:         .res 1          ; How many have got on
on_time:        .res 1          ; How many stations it has reached in time
to_go:          .res 2          ; Pixels to the next stop. Below zero is too far
message_left:   .res 1          ; How long the message stays, in turns

column:         .res 2          ; The next column of the ground to draw
column_stop:    .res 1          ; The station that it comes before or belongs to
along:          .res 2          ; The column, counted from that station

people:         .res 1          ; How many are at the station
people_left:    .res 1          ; How many of them are still outside
people_stop:    .res 1          ; Which station that is

puff_wait:      .res 1          ; Pixels to go until the next puff of smoke
puff_next:      .res 1          ; Which one that will be

beat_at:        .res 1          ; Where the train was when the engine last beat
squealing:      .res 1          ; What the brakes sound like now

from:           .res 2
temp:           .res 1
count:          .res 1
sprite_at:      .res 1

.segment "BSS"
; Each part of the picture has its own place to look from: where it is across, and
; what to write to PICTURE_CONTROL. The next ones are worked out while these show.
PARTS = 5
part_x:         .res PARTS
part_control:   .res PARTS
next_x:         .res PARTS
next_control:   .res PARTS
wheels:         .res 1          ; The bank with the wheels as they are now

outbox:         .res 32         ; Columns to change in the picture next
sky:            .res 5*32       ; Rows 1 to 5 of the picture, sent a row at a time

MOST_PEOPLE = 6
person_x:       .res MOST_PEOPLE ; From the left edge when the train has stopped
person_y:       .res MOST_PEOPLE ; 0 once they are on the train

PUFFS = 6
puff_x:         .res PUFFS
puff_y:         .res PUFFS
puff_age:       .res PUFFS      ; 0 if there is none

; Modes
TITLE   = 0                     ; It drives itself
DRIVING = 1
ENDED   = 2
