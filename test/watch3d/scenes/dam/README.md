# dam — dam break over sand

Engine asks: 4 m reservoir behind a 2 m sand-ridge dam, released at step 0
by removing the ridge cells through an `Edit` list. Nothing is scripted to
flow; the column solver moves water, picks up sand as silt, drops it
downstream.

Watch for: bore front speed, sand ridge washed out, silt fan where the
channel widens. Loop resets by rebuilding the `World` (~24 s at 4 steps/frame).
