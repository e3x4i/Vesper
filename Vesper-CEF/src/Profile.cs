using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Net;
using System.Runtime.Serialization.Json;

namespace Vesper {
    public class Link {
        public string Title, Url;
        public Link() { }
        public Link(string title, string url) { Title = title; Url = url; }
    }

    public class Profile {
        public List<Link> Tabs = new List<Link>(), Favorites = new List<Link>(), History = new List<Link>();
        public List<Link> Shortcuts = new List<Link> {
            new Link("YouTube","https://www.youtube.com/"), new Link("GitHub","https://github.com/"),
            new Link("Discord","https://discord.com/app"), new Link("Gmail","https://mail.google.com/")
        };
        public bool Restore = true, Motion = System.Windows.SystemParameters.ClientAreaAnimation, ShowTime = true;
        public bool StillPortrait, NoMeteors, NoTransitions;
        public int Theme, Wallpaper;
        public string AccentHex, CustomExtension;
        public bool LowMemory;
        public int Selected, SleepMinutes = 5, Engine;
        public string Notes = "";
        public static readonly string[] Providers = {"Google", "DuckDuckGo", "Bing"};
        static readonly string[] Endpoints = {"https://www.google.com/search?q=", "https://duckduckgo.com/?q=", "https://www.bing.com/search?q="};
        static readonly HashSet<string> SearchOperators = new HashSet<string>(StringComparer.OrdinalIgnoreCase) {
            "site","filetype","inurl","intitle","intext","allinurl","allintitle","allintext","related","define","before","after","ext"
        };

        public static bool Web(string url) {
            return !string.IsNullOrWhiteSpace(url) && url.Length <= 8192 &&
                Uri.TryCreate(url, UriKind.Absolute, out var u) &&
                (u.Scheme == "https" || u.Scheme == "http") && u.Host.Length > 0 && u.UserInfo.Length == 0;
        }

        public string Resolve(string text, bool allowSearch = true) {
            string input = (text ?? "").Trim();
            if (input.Length == 0 || input.Length > 8192) return null;
            if (Web(input)) return new Uri(input).AbsoluteUri;
            string host = input.Split('/', '?', '#')[0];
            string hostname=host.Split(':')[0];
            bool local = hostname.Equals("localhost",StringComparison.OrdinalIgnoreCase)
                || (IPAddress.TryParse(hostname,out var ip) && IPAddress.IsLoopback(ip))
                || host=="[::1]" || host.StartsWith("[::1]:",StringComparison.Ordinal);
            int colon = input.IndexOf(':');
            if (colon>0 && Uri.CheckSchemeName(input.Substring(0,colon))) {
                // A DNS name with a port also satisfies the URI scheme grammar.
                string name=input.Substring(0,colon);
                bool port = (local || name.Contains(".")) && host.Length>colon+1 &&
                    host.Skip(colon+1).All(c=>c>='0' && c<='9');
                if (!port && !SearchOperators.Contains(name)) return null;
                if (port && !input.Any(char.IsWhiteSpace)) {
                    string url=(local?"http://":"https://")+input;
                    return Web(url)?new Uri(url).AbsoluteUri:null;
                }
            }
            if (!input.Any(char.IsWhiteSpace) && (local || host.Contains("."))) {
                string url = (local ? "http://" : "https://") + input;
                if (Web(url)) return new Uri(url).AbsoluteUri;
            }
            if (input.Contains("://") || !allowSearch) return null;
            return Endpoints[Engine] + Uri.EscapeDataString(input);
        }

        public static Profile Load(string file) {
            if (!File.Exists(file)) return new Profile();
            try {
                Profile p;
                using (var f = File.OpenRead(file))
                    p = (Profile)new DataContractJsonSerializer(typeof(Profile)).ReadObject(f);
                if (p.Engine < 0 || p.Engine >= Providers.Length) p.Engine = 0;
                p.Tabs = p.Tabs ?? new List<Link>();
                p.Shortcuts = p.Shortcuts ?? new List<Link>();
                p.History = p.History ?? new List<Link>();
                p.Favorites = p.Favorites ?? new List<Link>();
                p.Notes = p.Notes ?? "";
                p.Tabs = p.Tabs.Where(t => t != null && (Web(t.Url) || t.Url == "")).Take(80).ToList();
                p.Shortcuts = p.Shortcuts.Where(t => t != null && Web(t.Url)).Take(6).ToList();
                p.History = p.History.Where(t => t != null && Web(t.Url)).Take(300).ToList();
                p.Favorites = p.Favorites.Where(t => t != null && Web(t.Url)).ToList();
                return p;
            } catch (Exception) {
                File.Copy(file, file + ".bad-" + DateTime.UtcNow.Ticks);
                return new Profile();
            }
        }
        internal Profile Snapshot() {
            List<Link> Copy(List<Link> links) => links.Select(l=>new Link(l.Title,l.Url)).ToList();
            var copy=(Profile)MemberwiseClone();
            copy.Tabs=Copy(Tabs);
            copy.Favorites=Copy(Favorites);
            copy.History=Copy(History);
            copy.Shortcuts=Copy(Shortcuts);
            return copy;
        }
        public void Save(string file) {
            string tmp = file + ".new";
            using (var f = File.Create(tmp))
                new DataContractJsonSerializer(typeof(Profile)).WriteObject(f, this);
            if (File.Exists(file)) File.Replace(tmp, file, null);
            else File.Move(tmp, file);
        }
    }
}
