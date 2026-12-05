#!/bin/sh
# A stand-in ACP helper for the screencast gate (tests/gate-screencast.sh):
# on a prompt that asks for a screencast it asks for permission to record
# the screen, as a real helper does before a tool call, and only on a yes
# does it call `screencast.start` of mc on the live API (CHORA_BIN names
# the directory of choractl). On a no it records nothing. It answers by
# the order of the requests, as tests/fake-acp.sh does.
say() {
    printf '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"s1","update":%s}}\n' "$1"
}
read -r _ || exit 0
echo '{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":1,"agentCapabilities":{}}}'
read -r _ || exit 0
echo '{"jsonrpc":"2.0","id":2,"result":{"sessionId":"s1"}}'
id=3
while read -r prompt; do
    case "$prompt" in *session/prompt*) ;; *) continue ;; esac
    client=$(printf '%s' "$prompt" | sed -n 's/.*screencast\.start of the client \([a-z-]*\).*/\1/p')
    say '{"sessionUpdate":"tool_call","toolCallId":"t1","title":"Record the screen","kind":"execute","status":"pending"}'
    echo '{"jsonrpc":"2.0","id":"p1","method":"session/request_permission","params":{"sessionId":"s1","toolCall":{"toolCallId":"t1","title":"Record the screen (screencast.start of mc)","kind":"execute"},"options":[{"optionId":"yes","name":"Allow","kind":"allow_once"},{"optionId":"no","name":"Reject","kind":"reject_once"}]}}'
    read -r answer || exit 0
    case "$answer" in
    *'"yes"'*)
        if "${CHORA_BIN:?}/choractl" --name agent call "${client:-mc}" screencast.start >/dev/null 2>&1; then
            word="The screen is recorded."
        else
            word="The recorder did not start."
        fi
        ;;
    *) word="Not recorded." ;;
    esac
    say "{\"sessionUpdate\":\"agent_message_chunk\",\"content\":{\"type\":\"text\",\"text\":\"$word\"}}"
    echo "{\"jsonrpc\":\"2.0\",\"id\":$id,\"result\":{\"stopReason\":\"end_turn\"}}"
    id=$((id + 1))
done
