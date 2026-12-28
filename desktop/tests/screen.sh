#!/bin/sh
# Runs a test on Linux on a screen of its own, with a window manager and a session bus: screen.sh <command>
exec xvfb-run -a -s "-screen 0 1400x1000x24" dbus-run-session -- sh -c 'openbox > /dev/null 2>&1 & sleep 1; "$@"' sh "$@"
