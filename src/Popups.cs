using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows.Controls;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.Wpf;

namespace Vesper {
    partial class Browser {
        readonly HashSet<WebView2> openingPopups=new HashSet<WebView2>();
        void ReleasePopup(WebView2 view) {
            if(view==null || !openingPopups.Remove(view))return;
            Get<Grid>("Views").Children.Remove(view);
            view.Dispose();
        }
        void CancelPopups() {
            foreach(var v in openingPopups.ToArray())ReleasePopup(v);
        }
        async void OpenPopup(object sender,CoreWebView2NewWindowRequestedEventArgs e) {
            // An unassigned request must never fall back to an unmanaged window.
            e.Handled=true;
            var url=e.Uri;
            if(closing || !e.IsUserInitiated || !Profile.Web(url) || tabs.Count+openingPopups.Count>=80)return;
            var opener=tabs.FirstOrDefault(t=>t.Core==sender);
            if(opener==null)return;
            var deferred=e.GetDeferral();
            WebView2 view=null;
            Tab tab=null;
            try {
                view=CreateView(true);
                openingPopups.Add(view);
                await Initialize(view);
                if(closing || opener.Core!=sender || tabs.Count>=80 || view.CoreWebView2==null)return;
                tab=Add(url,false);
                if(tab==null)return;
                tab.Opener=new WeakReference<Tab>(opener);
                tab.View=view;
                openingPopups.Remove(view);
                tab.Core=view.CoreWebView2;
                tab.Loading=true;
                Wire(tab,view,tab.Core);
                // WebView2 navigates this previously unused controller after Complete.
                // This preserves opener, postMessage and the site's noopener policy.
                e.NewWindow=tab.Core;
                if(current==opener && !preferences && !drawerOpen)Select(tab);
                else { tab.LastActive=DateTime.UtcNow; Paint(tab); }
            } catch(Exception ex) {
                if(!closing && tab!=null && tab.View==view)Fail(tab,WebError(ex));
            } finally {
                try { deferred.Complete(); }
                catch(InvalidOperationException) { }
                catch(System.Runtime.InteropServices.COMException) { }
                ReleasePopup(view);
            }
        }
    }
}
