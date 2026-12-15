package org.bukkit.plugin;
import org.bukkit.event.Event;
public class SimplePluginManager {
    public volatile Thread dispatchedOn;
    public void callEvent(Event e) { dispatchedOn = Thread.currentThread(); }
}
