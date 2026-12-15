package org.bukkit.event;
public class Event {
    private final boolean async;
    public Event(boolean async) { this.async = async; }
    public boolean isAsynchronous() { return async; }
}
