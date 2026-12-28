using System;
using System.IO;
using System.Net;
using System.Net.Http;
using System.Security.Cryptography;
using System.Text;
using System.Web.Script.Serialization;
using System.Windows.Forms;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.WinForms;

// This process has a private stdout pipe to Mochy. Never put credentials in arguments.
class Monochrome : Form {
    const string Page = "https://monochrome.st/challenge";
    readonly WebView2 view = new WebView2 { Dock = DockStyle.Fill };
    readonly Timer timer = new Timer { Interval = 500 };
    readonly JavaScriptSerializer json = new JavaScriptSerializer();
    readonly string profile;
    readonly string cache;
    readonly byte[] entropy;
    readonly bool force;
    readonly DateTime deadline = DateTime.UtcNow.AddSeconds(100);
    string previous;

    Monochrome(string dir, bool renew) {
        profile = Path.GetFullPath(dir);
        cache = Path.Combine(profile, "monochrome.session");
        entropy = Encoding.UTF8.GetBytes(profile.ToUpperInvariant());
        force = renew;
        Text = "Mochy — Monochrome";
        ClientSize = new System.Drawing.Size(440, 220);
        StartPosition = FormStartPosition.CenterScreen;
        Controls.Add(view);
        timer.Tick += Check;
        Shown += Open;
    }

    [STAThread] static int Main(string[] args) {
        Application.EnableVisualStyles();
        var window = new Monochrome(args[0], args[1] == "renew");
        if (!window.force && File.Exists(window.cache)) {
            try {
                var bytes = ProtectedData.Unprotect(File.ReadAllBytes(window.cache), window.entropy, DataProtectionScope.CurrentUser);
                var saved = Encoding.UTF8.GetString(bytes);
                var session = window.json.Deserialize<Session>(saved);
                if (!Valid(session)) throw new ArgumentException("Invalid session");
                saved = window.json.Serialize(session);
                if (session.expires > Now() + 1800) {
                    Console.WriteLine(saved);
                    return 0;
                }
                if (session.expires > Now()) window.previous = saved;
            } catch (CryptographicException) { }
              catch (ArgumentException) { }
              catch (InvalidOperationException) { }
              catch (IOException) { }
        }
        if (window.force && File.Exists(window.cache)) {
            try { File.Delete(window.cache); }
            catch (IOException) { return 2; }
            catch (UnauthorizedAccessException) { return 2; }
        }
        Application.Run(window);
        if (window.previous != null) Console.WriteLine(window.previous);
        return 0;
    }

    static long Now() { return DateTimeOffset.UtcNow.ToUnixTimeSeconds(); }
    public class Session { public string session {get;set;} public long expires {get;set;} }
    internal static bool Valid(Session s) {
        if (s == null || String.IsNullOrWhiteSpace(s.session) || s.session.Length > 8192) return false;
        foreach (var c in s.session) if (Char.IsControl(c)) return false;
        s.session = s.session.Trim();
        if (s.expires > 100000000000L) s.expires /= 1000;
        return s.expires > Now() + 30 && s.expires <= 100000000000L;
    }

    async void Open(object sender, EventArgs args) {
        try {
            var env = await CoreWebView2Environment.CreateAsync(null, Path.Combine(profile, "MonochromeWeb"));
            await view.EnsureCoreWebView2Async(env);
            var web = view.CoreWebView2;
            web.Settings.AreHostObjectsAllowed = false;
            web.Settings.IsWebMessageEnabled = false;
            web.NavigationStarting += (s,e) => e.Cancel = e.Uri != Page;
            web.NewWindowRequested += (s,e) => e.Handled = true;
            web.PermissionRequested += (s,e) => e.State = CoreWebView2PermissionState.Deny;
            web.Navigate(Page);
            timer.Start();
        } catch { Close(); }
    }

    async void Check(object sender, EventArgs args) {
        timer.Stop();
        try {
            if (DateTime.UtcNow >= deadline) { Close(); return; }
            var web = view.CoreWebView2;
            string token = null;
            if (web.Source == Page) {
                var result = await web.ExecuteScriptAsync("document.querySelector('[name=cf-turnstile-response]')?.value || ''");
                token = json.Deserialize<string>(result);
            }
            if (IsDisposed) return;
            if (String.IsNullOrEmpty(token)) { timer.Start(); return; }
            using (var client = new HttpClient(new HttpClientHandler { AllowAutoRedirect = false })) {
                client.Timeout = TimeSpan.FromSeconds(12);
                client.DefaultRequestHeaders.UserAgent.ParseAdd(web.Settings.UserAgent);
                var body = new StringContent(json.Serialize(new {token}), Encoding.UTF8, "application/json");
                using (var response = await client.PostAsync("https://conductor.monochrome.st/session", body)) {
                    if (!response.IsSuccessStatusCode) { Close(); return; }
                    var session = json.Deserialize<Session>(await response.Content.ReadAsStringAsync());
                    if (IsDisposed) return;
                    if (!Valid(session)) { Close(); return; }
                    previous = json.Serialize(session);
                    var bytes = ProtectedData.Protect(Encoding.UTF8.GetBytes(previous), entropy, DataProtectionScope.CurrentUser);
                    var tmp = cache + ".tmp";
                    File.WriteAllBytes(tmp, bytes);
                    if (File.Exists(cache)) File.Replace(tmp, cache, null);
                    else File.Move(tmp, cache);
                }
            }
        } catch { }
        Close();
    }
}
