; The demo: how the game plays itself.

DEMO_LOAD = 6                   ; Take a load home when it is this big
BLOCKED   = $80                 ; In `route`: don't go here

; Start working out which way to go at the next place, while on the way there.
think_ahead:
        ldy place+HAMSTER
        lda walking
        beq :+
        ldx #HAMSTER
        jsr next_place
:       ; Carry on into the search.

; Find the nearest pellet to the place in Y, or the nest if the cheeks are full
; enough. The answer is the first step towards it, in `plan`.
;
; This is a breadth-first search. Look at every place one step away, then two,
; and so on. `queue` holds the places reached but not yet looked at. `route`
; remembers, for each place reached, which way to set off to get there, plus
; one.
start_search:
        sty queue
        lda #0
        sta head
        ldx #PLACES-1
:       sta route,x
        dex
        bpl :-
        jsr block_owls
        ldy queue
        lda #BLOCKED            ; No need to come back here
        sta route,y
        lda #1
        sta tail
        sta searching
        rts

; Searching the whole maze takes longer than one turn has to spare, so look at
; a few places each turn.
search_more:
        lda searching
        beq @done
        lda #4
        sta budget
@place: ldx head
        cpx tail
        bne :+
        jmp run_away            ; Nowhere left to look
:       inc head
        ldy queue,x
        sty here
        lda route,y
        sta first
        lda links,y
        sta open

        ldx #3
@way:   lda way_bit,x
        and open
        beq @next
        lda here
        clc
        adc way_change,x
        tay
        lda route,y
        bne @next               ; Been there already
        lda first
        cmp #BLOCKED
        bne :+
        txa                     ; This is the first step
        clc
        adc #1
:       sta route,y
        jsr is_goal
        beq @found
        tya
        ldy tail
        sta queue,y
        inc tail
@next:  dex
        bpl @way
        dec budget
        bne @place
@done:  rts

@found: ldx route,y
        dex
        jmp found_way

; We are at the place, so the answer can't wait.
finish_search:
        jsr search_more
        lda searching
        bne finish_search
        rts

; Is the place in Y where we want to go? If so, the Z flag is set.
is_goal:
        lda cheeks
        cmp #DEMO_LOAD
        bcs @home
        cmp unbanked
        beq @home               ; The rest are already in our cheeks
        lda pellets,y
        eor #1
        rts
@home:  cpy #NEST
        rts

; Treat each owl's place, and the one it is heading for, as walls.
block_owls:
        ldx #ACTORS-1
@owl:   ldy place,x
        lda #BLOCKED
        sta route,y
        jsr next_place
        lda #BLOCKED
        sta route,y
        dex
        bne @owl
        rts

; Set Y to the place actor X is heading for.
next_place:
        ldy heading,x
        lda place,x
        clc
        adc way_change,y
        tay
        rts

; There is no safe way to the goal. Take any way that isn't blocked.
run_away:
        ldx #3
@way:   ldy queue               ; Where the search started
        lda links,y
        and way_bit,x
        beq @next
        tya
        clc
        adc way_change,x
        tay
        lda route,y
        cmp #BLOCKED
        bne found_way
@next:  dex
        bpl @way                ; When none is left, X is now NO_WAY
found_way:
        stx plan
        lda #0
        sta searching
        rts

; Between places, turn back if an owl is coming the other way.
dodge_owls:
        lda walking
        beq @done
        ldx #HAMSTER
        jsr next_place
        sty target
        ldx #ACTORS-1
@owl:   lda heading,x
        cmp heading+HAMSTER     ; Going our way, so not coming at us
        beq @next
        lda place,x
        cmp target
        beq @turn
        jsr next_place
        cpy target
        beq @turn
@next:  dex
        bne @owl
@done:  rts
@turn:  lda heading+HAMSTER
        eor #2
        sta wanted
        rts
