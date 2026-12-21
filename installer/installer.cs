// ponytail: pemasang satu berkas. Menyalin app ke %LOCALAPPDATA%, bikin shortcut Start Menu.
// Kurang: entri "Add/Remove Programs" di registry. Tambah kalau perlu hapus lewat Settings Windows.
using System;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Windows.Forms;

static class Program
{
    const string AppName = "SmartRemote Plus";

    static string Dir
    {
        get
        {
            return Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                "SmartRemotePlus");
        }
    }

    static string Exe { get { return Path.Combine(Dir, "SmartRemotePlus.exe"); } }

    static string StartMenu
    {
        get
        {
            return Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.Programs),
                AppName + ".lnk");
        }
    }

    [STAThread]
    static int Main(string[] args)
    {
        bool silent = Array.IndexOf(args, "/S") >= 0;

        if (Array.IndexOf(args, "/uninstall") >= 0)
        {
            try { File.Delete(Exe); } catch { }
            try { File.Delete(StartMenu); } catch { }
            try { Directory.Delete(Dir, true); } catch { }
            if (!silent) MessageBox.Show(AppName + " dihapus.", AppName);
            return 0;
        }

        if (!silent)
        {
            var ok = MessageBox.Show(
                "Pasang " + AppName + "?\n\nDipasang untuk pengguna ini saja, lalu ditambahkan ke Start Menu.",
                AppName + " - Pemasang",
                MessageBoxButtons.OKCancel, MessageBoxIcon.Question);
            if (ok != DialogResult.OK) return 1;
        }

        Directory.CreateDirectory(Dir);
        try { File.Delete(Path.Combine(Dir, AppName + ".exe")); } catch { }
        using (var s = Assembly.GetExecutingAssembly().GetManifestResourceStream("app.exe"))
        using (var o = File.Create(Exe))
        {
            if (s == null) { MessageBox.Show("Berkas aplikasi tidak ada di dalam pemasang.", AppName); return 2; }
            s.CopyTo(o);
        }

        string self = Assembly.GetExecutingAssembly().Location;
        try { File.Copy(self, Path.Combine(Dir, "Uninstall.exe"), true); } catch { }

        try
        {
            MakeShortcut(StartMenu, Exe, AppName);
            MakeShortcut(
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs), "Hapus " + AppName + ".lnk"),
                Path.Combine(Dir, "Uninstall.exe"), "Hapus " + AppName);
        }
        catch (Exception e)
        {
            MessageBox.Show("Gagal membuat shortcut: " + e.Message, AppName);
            return 3;
        }

        if (!silent)
        {
            var run = MessageBox.Show(
                "Terpasang. Buka " + AppName + " sekarang?",
                AppName, MessageBoxButtons.YesNo, MessageBoxIcon.Information);
            if (run == DialogResult.Yes) Process.Start(Exe);
        }
        return 0;
    }

    // WScript.Shell lewat late binding: tanpa rujukan COM tambahan saat kompilasi.
    static void MakeShortcut(string lnk, string target, string desc)
    {
        var t = Type.GetTypeFromProgID("WScript.Shell");
        var shell = Activator.CreateInstance(t);
        var sc = t.InvokeMember("CreateShortcut", BindingFlags.InvokeMethod, null, shell, new object[] { lnk });
        var sct = sc.GetType();
        sct.InvokeMember("TargetPath", BindingFlags.SetProperty, null, sc, new object[] { target });
        sct.InvokeMember("WorkingDirectory", BindingFlags.SetProperty, null, sc, new object[] { Path.GetDirectoryName(target) });
        sct.InvokeMember("Description", BindingFlags.SetProperty, null, sc, new object[] { desc });
        sct.InvokeMember("Save", BindingFlags.InvokeMethod, null, sc, new object[0]);
    }
}
