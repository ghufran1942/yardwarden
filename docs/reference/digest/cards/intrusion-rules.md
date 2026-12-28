# intrusion-rules

Approach, fence crossing, peeking, alert levels, rule test, reasons, learned routine. Locators: `sources/<ID>.md`.

## Requirements
- S1-R02: The model finds people and rules find intrusions; rules can be read, tested, and changed without training.
- S1-R12: F4: Let the user draw zones, fence lines, door areas, window areas, and privacy masks.
- S1-R13: F5: Detect approach, fence crossing, and peeking as separate events.
- S1-R15: F7: Support Home, Away, and Night modes, with schedules.
- S1-R41: F33: Test a rule change on old video before it becomes active.
- S1-R42: F34: Show the reason for each alert in plain words.
- S1-R49: F41: Learn normal events, and suggest fewer alerts for them.
- S1-R50: F42: Apply all intrusion rules to live video in real time; the rule test on old video uses the same code.
- S1-C05: Q8 False alerts: Fewer than 1 for each camera each day, after setup.
- S1-C15: Q22 Rule test: A test of 7 days for one camera takes less than 1 minute, when only the zones or times change.

## Events and levels
- S1-R238: The position of the feet decides the zone; the center of the box is wrong when a person stands near a fence.
- S1-R239: All intrusion rule times are starting values that the user can change.
- S1-C62: Approach is true when the person is in the approach area and gets nearer to the door for 1.5 seconds; common false alert: a person who walks past on the sidewalk.
- S1-C63: Fence crossing is true when the feet cross the fence line inward, or stay in the yard for 1 second; common false alert: a person behind the fence who seems to be inside.
- S1-C64: Peeking is true when the person is in the window area for 3 seconds, with the head turned to the window; common false alert: a gardener or a window cleaner.
- S1-C65: Peeking, head not visible, is true when the person is in the window area for 8 seconds; common false alert: a gardener or a window cleaner.
- S1-C66: If the tracker loses a person and finds a person again in the same area in 30 seconds, the platform adds to the same event and does not send a second alert.
- S1-I49: Alert level for Approach: Home = Record only; Away = Notify; Night = Notify.
- S1-I50: Alert level for Fence crossing: Home = Notify; Away = Urgent; Night = Urgent.
- S1-I51: Alert level for Peeking: Home = Notify; Away = Urgent; Night = Urgent.
- S1-X29: A known face can lower the level of an approach event only; it never lowers fence crossing or peeking, because face recognition can be wrong.
- S1-R240: The platform always records the event.
- S1-R196: Locate: the event engine uses the position of the feet to find the zone.
- S1-R197: Check the rules: the event engine compares the path and the time with the approach, fence, and window rules.
- S1-R198: Check the head: for a person near a window, a pose model finds if the head is turned to the window.
- S1-R199: Save the event: when a rule is true, the engine saves the event to disk with its reason, before any other step.
- S1-C43: Join: the engine adds the event to an open event if the same person was seen in the last 30 seconds, or on another camera.
- S1-C44: Close: the event ends when the person leaves and does not return in 30 seconds; the recorder keeps the full clip.
- S1-R201: Set the level: the alert service uses the event, the mode, the known face, and the learned routine.
- S1-R210: The intrusion rules measure seconds, not frames, so they work the same at each rate.

## Rule test and reasons
- S1-R261: The user changes a zone, a time, or a level, and sees what the change does before it becomes active.
- S1-R262: The user selects a camera and a period, such as the last 7 days.
- S1-R263: The platform applies the new rule to the saved tracks; it does not run the model again, so the test is fast.
- S1-R264: The rule test page shows the alerts that stay, the alerts that go away, and the new alerts, each with its clip.
- S1-R265: The user accepts or rejects the rule change.
- S1-R266: A test of a different model must process the video again, so it takes much longer; it runs when the load is low.
- S1-R267: Each alert has one sentence, such as "Person in the window area for 9 seconds, with the head turned to the window."
- S1-R268: The alert page shows the path, the zone, the rule, and the score; a button opens the rule test for this alert.

## Learned routine
- S1-D08: Learned routine: events that repeat, such as a mail carrier at noon, for which the platform suggests fewer alerts.
- S1-C67: The platform looks for the same type of event, at a similar time, with a similar path and duration, at least 5 times in 14 days.
- S1-X35: The platform shows the clips to the user and asks for permission; it never makes an alert quieter without permission.
- S1-R279: After permission, the routine event is recorded but sends no phone alert.
- S1-R280: If the person stays longer, uses a different path, or comes at a different time, the normal alert is sent.
- S1-C68: The routine ends after 30 days if the event does not repeat.
- S1-X36: A learned routine applies only to approach events; it never applies to fence crossing or peeking, and it is off in Away and Night modes unless the user turns it on.
- S1-X49: Risk: an intruder acts like a normal visitor; effect: a learned routine hides a real approach; response: use routines only for approach events, always record, and send an alert if the person stays longer or leaves the usual path.

## Risks and live test
- S1-R290: Risk: too many false alerts; effect: users turn off alerts; response: test on full days of real video, and use the second check to reject weak alerts.
- S1-R291: Risk: peeking is hard to see at night; effect: missed events; response: use a longer time rule when the head is not visible.
- S1-C77: Live test "Real events are found": people who agree act out approach and fence crossing, 20 times each, half of them at night; pass = at least 18 of 20 for each event.
- S1-C78: Live test "Normal movement is ignored": people walk past the house 20 times and do not enter; pass = no more than 1 alert.
- S1-C79: Live test "False alerts": the camera runs for 7 days; pass = fewer than 1 each day.
- S1-C80: Live test "Speed": compare the time in the video with the time of the alert; pass = 95% in less than 2 seconds after the rule becomes true.
