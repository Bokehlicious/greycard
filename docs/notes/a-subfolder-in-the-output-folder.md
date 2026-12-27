# A Subfolder in the Output folder (2026-12-27)

The export menu's Subfolder was always made beside each original, and
an Output folder was the other way to export: choosing one emptied the
Subfolder, since the field would otherwise have won. A photographer who
sends every shoot to one place, `~/Exports`, with `web` and `print`
inside it, had to choose the inner folder itself each time, and a
preset could not name it (issue 1013).

A name in Subfolder now brings a choice of where it is made: Beside
each original, as before and the default, or In the Output folder. The
choice is shown only with a name typed, since with none there is
nothing to place. It is a field of the sheet, `export_subfolder_in`, so
a preset, the last settings, and a queued batch each keep their own. A
preset or a settings file from before has no such field and reads as
Beside each original, as does a place this build does not know.

Choosing an Output folder keeps the Subfolder. With the subfolder beside
each original, the folder just chosen would be passed over, which is why
the field was emptied; the choice is now moved to In the Output folder
instead, so the files go where the user pointed and the name is still
there. Beside each original is one click back.

The queue's `Set` always held both a folder and a subfolder, and the
folder won. Now the two together are the subfolder inside the folder, in
the one place the names are given (`queue::named_as`), so the overwrite
question, the numbering, and the queue's batches follow. The Output
folder itself is still never made: only what is inside it is, so a drive
not mounted is not written over by a folder of its name. A subfolder
that turns out to be a frame's own folder counts as beside that frame,
and minds the camera's files there.

In the top bar's Export menu, a preset with its subfolder in the Output
folder asks for that folder first, as one with no subfolder does.
