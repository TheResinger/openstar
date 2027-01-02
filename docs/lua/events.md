# Events

The client tells addons what happens through named events:

```lua
Apollo.RegisterEventHandler("TargetUnitChanged", "OnTargetUnitChanged", self)

function PadStatus:OnTargetUnitChanged(unitTarget)
end
```

The second argument is the name of a method of the third. `Apollo.RemoveEventHandler` takes the handler away again.

- The [list of events](reference/events.md) has each event the client fires, with the types of its arguments and whether
  Openstar fires it.
- [](../LUA_EVENTS_TODO.md) has the events the stock addons wait for, by subject, and who uses them. It also says what "fired"
  can get wrong.

Addons send events to each other with `Event_FireGenericEvent("MyAddon_Something", ...)`. The handlers run at once, before the
call returns.

## Every frame, and timers

`NextFrame` comes each frame and `FrameCount` every fourth. For anything slower, use a timer:

```lua
self.timer = ApolloTimer.Create(0.5, true, "OnTimer", self)   -- seconds, whether it repeats
```

## Window events

A form's `<Event Name="ButtonSignal" Function="OnClick"/>` calls `OnClick(wndHandler, wndControl, ...)` of the table given to
`Apollo.LoadForm`. What follows the two windows depends on the event:
[the arguments of each](../LUA_API.md#window-event-arguments-it-documents).

## Openstar's own

`OpenstarControllerChanged` and `OpenstarControllerCaptured` come from the
[controller library](../CONTROLLER_ADDON.md#events). The original client never fires them.
