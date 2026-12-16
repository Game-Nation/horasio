package net.minecraft.world.chunk.storage;
import java.io.OutputStream;
import java.util.zip.DeflaterOutputStream;
public final class RegionFileVersion {
    interface Wrapper<T> { T wrap(T value) throws java.io.IOException; }
    private static final Wrapper<OutputStream> WRAPPER = DeflaterOutputStream::new;
    public static OutputStream wrap(OutputStream out) throws java.io.IOException { return WRAPPER.wrap(out); }
}
