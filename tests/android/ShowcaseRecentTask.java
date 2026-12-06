// SPDX-License-Identifier: Apache-2.0
import android.os.Bundle;
import android.os.Looper;
import java.lang.reflect.Method;

/** Select or dismiss a known Showcase task through the operations Android Recents uses. */
public final class ShowcaseRecentTask {
    public static void main(String[] args) throws Exception {
        Looper.prepareMainLooper();
        Object manager = Class.forName("android.app.ActivityTaskManager")
            .getMethod("getService").invoke(null);
        Class<?> api = Class.forName("android.app.IActivityTaskManager");
        int task = Integer.parseInt(args[1]);
        if (args[0].equals("dismiss")) {
            Method dismiss = api.getMethod("removeTask", int.class);
            if (!(Boolean) dismiss.invoke(manager, task)) {
                throw new IllegalStateException("Android rejected task dismissal");
            }
        } else {
            Method select = api.getMethod("startActivityFromRecents", int.class, Bundle.class);
            int result = (Integer) select.invoke(manager, task, null);
            if (result < 0) throw new IllegalStateException("Android rejected task selection: " + result);
        }
    }
}
