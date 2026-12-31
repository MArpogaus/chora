# The modules of the tags of the panel: turns the answer of
# `tiling.get_tags` into nine lines of JSON, one for each custom module of
# waybar from tag 1 to tag 9. It takes
# the output of the bar from WAYBAR_OUTPUT_NAME, else the focused output.
# The text is the number; the class is
# one of current (shown, also when empty), occupied, empty, and urgent
# besides; a current tag on an output that is not the focused one is away.
# A tag that the output does not have gives no text, so the module hides.
# The look is style.css, not markup.
# Usage: jq -c -f tags.jq ANSWER
.outputs
| (map(select(.name == env.WAYBAR_OUTPUT_NAME)) + map(select(.focused)))[0]
| .focused as $here
| .tags as $tags
| range(1; 10) as $n
| first(($tags[] | select(.tag == $n)), null) as $t
| if $t == null then {text: ""} else
  {text: ($t.tag | tostring),
   class: ([if $t.shown then "current" elif $t.occupied then "occupied" else "empty" end]
           + [if $t.shown and ($here | not) then "away" else empty end]
           + [if $t.urgent then "urgent" else empty end])}
  end
