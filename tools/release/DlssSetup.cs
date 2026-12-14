// SPDX-License-Identifier: GPL-3.0-or-later
// Built with the Windows .NET Framework compiler. No runtime code is embedded.
using System;
using System.Drawing;
using System.IO;
using System.IO.Compression;
using System.Net;
using System.Reflection;
using System.Security.Cryptography;
using System.Threading.Tasks;
using System.Windows.Forms;

#if COVE
[assembly: AssemblyTitle("Moonveil Cove DLSS Setup")]
[assembly: AssemblyVersion("1.1.0.0")]
#else
[assembly: AssemblyTitle("Moonveil DLSS Setup")]
[assembly: AssemblyVersion("1.0.6.0")]
#endif

internal sealed class DlssSetup : Form
{
#if COVE
    const string App = "Moonveil Cove", Shortcut = "Moonveil Cove", Version = "1.1.0";
#else
    const string App = "Moonveil", Shortcut = "Moonveil DX12", Version = "1.0.6";
#endif
    const string Source = "https://github.com/NVIDIA-RTX/Streamline/releases/download/v2.14.16/streamline-sdk-v2.14.16.zip";
    const string ArchiveHash = "32041E51DB0CAB709A271B72A352281B690C2ABBD669A827809401A5DD23956B";
    const string Folder = "dlss-2.14.16";
    static readonly string[] Files = {
        "bin/x64/sl.interposer.dll", "bin/x64/sl.common.dll",
        "bin/x64/sl.dlss.dll", "bin/x64/nvngx_dlss.dll",
        "bin/x64/nvngx_dlss.license.txt", "license.txt", "3rd-party-licenses.md"
    };
    readonly RichTextBox terms = new RichTextBox();
    readonly CheckBox accept = new CheckBox();
    readonly Button install = new Button(), close = new Button();
    readonly Label message = new Label();
    readonly ProgressBar progress = new ProgressBar();
    WebClient transfer;
    bool busy, cancel;

    static string Read(string key) {
        using (var reader = new StreamReader(Assembly.GetExecutingAssembly().GetManifestResourceStream(key)))
            return reader.ReadToEnd();
    }

    internal DlssSetup() {
        Text = App + "   /   Optional graphics";
        Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath);
        Font = new Font("Segoe UI", 10);
        BackColor = Color.FromArgb(7, 22, 43);
        ForeColor = Color.White;
        StartPosition = FormStartPosition.CenterScreen;
        AutoScaleDimensions = new SizeF(96, 96);
        AutoScaleMode = AutoScaleMode.Dpi;
        ClientSize = new Size(710, 585);
        MinimumSize = new Size(650, 510);
        var title = new Label { Text = "DLSS Super Resolution", Font = new Font("Segoe UI", 19, FontStyle.Bold),
            ForeColor = Color.Aquamarine };
        title.SetBounds(24,16,600,42);
        var intro = new Label { Text = "Optional for compatible GPUs. Ray tracing works without this download.\r\nSource: NVIDIA-RTX / Streamline 2.14.16 on GitHub   ·   276 MB download" };
        intro.SetBounds(26,64,600,51);
        terms.SetBounds(28,120,654,276);
        terms.Anchor = AnchorStyles.Top | AnchorStyles.Bottom | AnchorStyles.Left | AnchorStyles.Right;
        terms.ReadOnly = true;
        terms.DetectUrls = false;
        terms.BackColor = Color.FromArgb(17, 41, 63);
        terms.ForeColor = Color.WhiteSmoke;
        terms.Text = Read("rtx") + "\n\nStreamline\n\n" + Read("streamline");
        terms.Select(0,0);
        terms.VScroll += delegate { BeginInvoke((Action)CheckEnd); };
        terms.KeyUp += delegate { CheckEnd(); };
        terms.Resize += delegate { if (Visible) CheckEnd(); };
        message.SetBounds(27,405,652,43);
        message.Text = "Read to the end to enable the checkbox. You can close this window to skip.";
        accept.SetBounds(28,448,ClientSize.Width-56,34);
        accept.BackColor = Color.FromArgb(226, 239, 244);
        accept.ForeColor = BackColor;
        accept.Padding = new Padding(10,0,0,0);
        accept.Text = "I agree to the NVIDIA license terms above for this optional download.";
        accept.Enabled = false;
        accept.CheckedChanged += delegate { install.Enabled = accept.Enabled && accept.Checked; };
        progress.SetBounds(28,489,654,8);
        close.SetBounds(28,518,148,42);
        close.Text = "Skip";
        close.ForeColor = Color.Black;
        close.BackColor = Color.WhiteSmoke;
        close.Click += delegate { Close(); };
        install.SetBounds(417,518,265,42);
        install.Text = "Download and install";
        install.BackColor = Color.Aquamarine;
        install.ForeColor = Color.Black;
        install.Enabled = false;
        install.Click += Download;
        foreach (var c in new Control[] {message, accept, progress})
            c.Anchor = AnchorStyles.Bottom | AnchorStyles.Left | AnchorStyles.Right;
        install.Anchor = AnchorStyles.Right | AnchorStyles.Bottom;
        close.Anchor = AnchorStyles.Left | AnchorStyles.Bottom;
        Controls.AddRange(new Control[]{title,intro,terms,message,accept,progress,install,close});
        CancelButton = close;
        FormClosing += delegate(object sender, FormClosingEventArgs e) {
            if (!busy) return;
            e.Cancel = true;
            cancel = true;
            if (transfer != null) transfer.CancelAsync();
        };
    }

    void CheckEnd() {
        if (busy || accept.Enabled || !install.Visible) return;
        var last = terms.GetPositionFromCharIndex(terms.Text.TrimEnd().Length - 1);
        if (last.Y < 0 || last.Y >= terms.ClientSize.Height || terms.GetCharIndexFromPosition(
                new Point(terms.ClientSize.Width-3, terms.ClientSize.Height-3)) < terms.Text.TrimEnd().Length-2) return;
        accept.Enabled = true;
        message.Text = "If you agree, check the box and select Download and install.";
    }

    // Hash and unzip through the same open file. Never use archive paths as destinations.
    internal static void Extract(string zip, string stage) {
        using (var file = File.OpenRead(zip))
        using (var sha = SHA256.Create()) {
            if (BitConverter.ToString(sha.ComputeHash(file)).Replace("-", "") != ArchiveHash)
                throw new InvalidDataException("The download did not match NVIDIA's published SHA-256.");
            file.Position = 0;
            using (var archive = new ZipArchive(file, ZipArchiveMode.Read)) {
                foreach (string name in Files) {
                    var entry = archive.GetEntry(name);
                    if (entry == null) throw new InvalidDataException("Missing file: " + name);
                    entry.ExtractToFile(Path.Combine(stage, Path.GetFileName(name)));
                }
            }
        }
#if COVE
        File.WriteAllText(Path.Combine(stage, ".moonveil-cove"), ArchiveHash);
#endif
    }

    async void Download(object sender, EventArgs e) {
        if (!accept.Enabled || !accept.Checked || busy) return;
        string root = AppDomain.CurrentDomain.BaseDirectory;
        string dest = Path.Combine(root, Folder);
        string stage = Path.Combine(root, ".download-" + Guid.NewGuid().ToString("N"));
        string zip = Path.Combine(stage,"streamline.zip");
        busy = true;
        accept.Enabled = install.Enabled = false;
        close.Text = "Cancel";
        progress.Value = 0;
        try {
            if (Directory.Exists(dest))
                throw new IOException("The runtime folder already exists. Quit Moonveil and remove the optional files via the Start menu to reinstall.");
            Directory.CreateDirectory(stage);
            message.Text = "Connecting to NVIDIA's release on GitHub…";
            ServicePointManager.SecurityProtocol = SecurityProtocolType.Tls12;
            using (transfer = new WebClient()) {
                transfer.Headers[HttpRequestHeader.UserAgent] = "Moonveil-DLSS-Setup/" + Version;
                transfer.DownloadProgressChanged += delegate(object s, DownloadProgressChangedEventArgs a) {
                    progress.Value = Math.Max(0,Math.Min(100,a.ProgressPercentage));
                    message.Text = "Downloading   ·   " + a.BytesReceived / 1000000 + " MB of 276 MB";
                };
                await transfer.DownloadFileTaskAsync(new Uri(Source), zip);
            }
            transfer = null;
            message.Text = "Checking SHA-256 and extracting the selected graphics files…";
            await Task.Run(delegate { Extract(zip,stage); });
            File.Delete(zip);
            if (cancel) return;
            Directory.Move(stage,dest);
            progress.Value = 100;
            accept.Visible = install.Visible = false;
            message.Text = "Installed. Quit any running aquarium from the tray, then open " + Shortcut + ".\r\nCheck DLSS SR in the dock to see whether it is active.";
            close.Text = "Done";
        } catch (Exception error) {
            message.Text = error.Message;
            close.Text = "Close";
            install.Enabled = accept.Enabled = true;
        } finally {
            transfer = null;
            busy = false;
            if (Directory.Exists(stage)) {
                try {
                    File.Delete(zip);
                    foreach (string name in Files) File.Delete(Path.Combine(stage,Path.GetFileName(name)));
                    Directory.Delete(stage);
                } catch (IOException) {} catch (UnauthorizedAccessException) {}
            }
            if (cancel) Close();
        }
    }

    [STAThread] static void Main() {
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        string dest = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, Folder);
        if (Directory.Exists(dest)) {
            if (MessageBox.Show("Optional runtime folder detected. Remove the Moonveil DLSS files? Quit Moonveil first. You can run this setup again to reinstall.",
                App + " DLSS Setup", MessageBoxButtons.YesNo, MessageBoxIcon.Question, MessageBoxDefaultButton.Button2) != DialogResult.Yes) return;
            try {
                if ((File.GetAttributes(dest) & FileAttributes.ReparsePoint) != 0) throw new IOException("Unexpected folder link.");
#if COVE
                string owner = Path.Combine(dest, ".moonveil-cove");
                if (!File.Exists(owner) || File.ReadAllText(owner) != ArchiveHash)
                    throw new IOException("This folder was not installed by Cove. Nothing was removed.");
#endif
                foreach (string name in Files) File.Delete(Path.Combine(dest, Path.GetFileName(name)));
#if COVE
                File.Delete(owner);
#endif
                Directory.Delete(dest);
                MessageBox.Show("Removed. Ray tracing is still available in " + Shortcut + ".", App);
            } catch (Exception error) {
                MessageBox.Show(error.Message, "Could not finish removing DLSS files");
            }
            return;
        }
        Application.Run(new DlssSetup());
    }
}
