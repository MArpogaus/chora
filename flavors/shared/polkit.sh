#!/bin/sh
# The window that asks for the password when a program needs the rights of an
# administrator: the polkit agent of another desktop, the first one that the
# person installed. Without one, polkit refuses each such act without a word.
# Usage: sh polkit.sh
PATH=$PATH:/usr/libexec:/usr/libexec/kf6:/usr/lib:/usr/lib/polkit-gnome:/usr/lib/mate-polkit
for agent in lxqt-policykit-agent xfce-polkit polkit-mate-authentication-agent-1 \
    polkit-gnome-authentication-agent-1 polkit-kde-authentication-agent-1; do
    found=$(command -v "$agent") && exec "$found"
done
echo "polkit.sh: no polkit agent is installed, for example lxqt-policykit; programs cannot ask for the password" >&2
