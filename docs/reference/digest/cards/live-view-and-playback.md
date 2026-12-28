# live-view-and-playback

Motion focus, playback, timeline, motion level. Locators: `sources/<ID>.md`.

## Requirements
- S1-R25: F17: Enlarge the cameras that detect motion in the live view, and let the user turn this off.
- S1-R26: F18: Play back recorded video by date and time, for one camera or for several cameras together.
- S1-R27: F19: Highlight each time with motion on the playback timeline, and let the user go to the next or previous motion.
- S1-C07: Q12 Frame rates: Detection runs at 15 frames per second by default; live view and recording keep the full camera frame rate, and detection load does not change them.
- S1-C08: Q14 Playback: Video starts less than 1 second after the user selects a time.

## Motion focus
- S1-R327: The live view enlarges the cameras that detect motion, so the user sees the activity immediately.
- S1-R218: Motion focus, no cameras with motion: normal grid, with all cards at the same size.
- S1-R219: Motion focus, 1 camera with motion: that camera fills the page.
- S1-R220: Motion focus, 2 or more cameras with motion: those cameras share the page as large cards, and the other cameras become a row of small cards.
- S1-R221: Motion focus, too many cameras to fit: cameras with intrusion events come first, then the newest motion; the others stay in the small row.
- S1-C55: A camera stays large for 10 seconds after its motion stops, which prevents fast layout changes.
- S1-R222: Large cards keep their positions while new cameras join, so the video does not jump.
- S1-C56: If the user selects a camera or closes the large view, the user's choice stays for 60 seconds.
- S1-R223: Small cards use the low-resolution stream, and large cards use the high-resolution stream; the small video stays visible until the large one is ready.
- S1-I44: Setting "Motion focus": On or off; default On.
- S1-I45: Setting "Trigger": Any motion, a person, or an intrusion event; default Any motion.
- S1-I46: Setting "Cameras": All, or selected cameras; default All.
- S1-C57: Setting "Time after motion stops": 5 to 60 seconds; default 10 seconds.
- S1-R224: Each screen keeps its own motion focus settings; a wall tablet can use motion focus while a phone does not.
- S1-X27: A browser does not let a page take the full screen without a click; the camera fills the page by default, and for a wall screen the user can start the browser in kiosk mode to use the full screen.

## Playback and timeline
- S1-R328: The user can find activity in a full day of video without watching it.
- S1-I47: The timeline has three rows: the events row shows what occurred, the motion row shows when and how much (bar height shows motion), and the video row shows where a recording exists (a gap is marked "no video").
- S1-I48: Timeline figure, title "Bar height shows motion, and marks show events": a vertical playhead shows the time 14:05:12; event marks are a blue circle for Person and a red diamond for Fence crossing; the time axis has the hour labels 13:00, 14:00 and 15:00.
- S1-R225: Playback control: select a date; the calendar marks the days that have events.
- S1-C58: Playback control: play, pause, go one frame, or skip 10 seconds in each direction.
- S1-C59: Playback control: play at 0.5 to 16 times the normal speed.
- S1-R226: Playback control: go to the next or previous motion or event.
- S1-R227: Playback control: play only the parts with motion.
- S1-R228: Playback control: play several cameras at the same time, on one shared timeline.
- S1-R229: Playback control: save a part of the video as a clip, or download it.
- S1-R230: Playback control: return to live video with one button.
- S1-C60: Timeline control: zoom from 24 hours to 1 minute.
- S1-R231: Timeline control: move the pointer or a finger along the timeline to see a small preview image.
- S1-R232: Timeline control: show all motion, only people, or only intrusion events.
- S1-C61: The motion service measures motion one time each second and saves a level from 0 to 100.
- S1-R233: The hub keeps the motion levels for as long as it keeps the video.
- S1-R234: The timeline joins the motion levels into bars that fit the zoom.
- S1-X28: Motion inside a privacy mask does not count.
- S1-R235: Motion measurement does not need the detection model; if the model stops, the timeline still shows motion.
- S1-R236: Events use different shapes as well as colors, so a user who cannot see color differences can read the timeline.
- S1-R237: Some browsers cannot play H.265 video; for these browsers, the platform must convert the video during playback, which uses more compute.
