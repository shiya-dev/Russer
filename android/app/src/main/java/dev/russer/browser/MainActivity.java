package dev.russer.browser;

import android.app.*;
import android.os.*;
import android.net.Uri;
import android.graphics.Color;
import android.graphics.drawable.GradientDrawable;
import android.view.*;
import android.view.inputmethod.EditorInfo;
import android.webkit.*;
import android.widget.*;
import android.content.*;
import java.net.*;
import java.util.*;

public class MainActivity extends Activity {
    private LinearLayout root, tabBar, toolbar;
    private FrameLayout pageHost;
    private EditText address;
    private final ArrayList<Tab> tabs = new ArrayList<>();
    private int active = -1;
    private android.content.SharedPreferences prefs;

    private static class Tab {
        WebView view;
        String title = "New tab";
        String url = "https://example.com/";
        Tab(WebView v) { view = v; }
    }

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().setStatusBarColor(Color.rgb(10,16,24));
        getWindow().setNavigationBarColor(Color.rgb(10,16,24));
        prefs = getSharedPreferences("russer", MODE_PRIVATE);
        buildUi();
        addTab(prefs.getString("home", "https://example.com/"));
    }

    private void buildUi() {
        root = new LinearLayout(this); root.setOrientation(LinearLayout.VERTICAL); root.setBackgroundColor(Color.rgb(11,16,24));
        tabBar = new LinearLayout(this); tabBar.setOrientation(LinearLayout.HORIZONTAL); tabBar.setPadding(8,6,8,5); tabBar.setBackgroundColor(Color.rgb(14,22,33));
        toolbar = new LinearLayout(this); toolbar.setGravity(Gravity.CENTER_VERTICAL); toolbar.setPadding(8,7,8,8); toolbar.setBackgroundColor(Color.rgb(17,26,38));
        address = new EditText(this); address.setSingleLine(true); address.setTextColor(Color.rgb(239,247,251)); address.setHintTextColor(Color.rgb(129,148,168));
        GradientDrawable addressBg = new GradientDrawable(); addressBg.setColor(Color.rgb(12,21,32)); addressBg.setCornerRadius(dp(11)); addressBg.setStroke(dp(1),Color.rgb(48,68,88)); address.setBackground(addressBg); address.setPadding(dp(12),0,dp(12),0);
        address.setHint("Search or enter website"); address.setTextSize(14); address.setImeOptions(EditorInfo.IME_ACTION_GO);
        address.setSelectAllOnFocus(true);
        address.setOnEditorActionListener((v, action, event) -> { if(action==EditorInfo.IME_ACTION_GO || (event!=null && event.getKeyCode()==KeyEvent.KEYCODE_ENTER)){ loadAddress(address.getText().toString()); return true;} return false;});
        addButton(toolbar,"‹",()->{ if(current()!=null && current().view.canGoBack()) current().view.goBack(); });
        addButton(toolbar,"›",()->{ if(current()!=null && current().view.canGoForward()) current().view.goForward(); });
        toolbar.addView(address,new LinearLayout.LayoutParams(0,dp(44),1));
        addButton(toolbar,"↻",()->{if(current()!=null) current().view.reload();});
        addButton(toolbar,"★",this::bookmark);
        addButton(toolbar,"⋮",this::menu);
        pageHost = new FrameLayout(this);
        root.addView(tabBar,new LinearLayout.LayoutParams(-1,dp(42)));
        root.addView(toolbar,new LinearLayout.LayoutParams(-1,dp(54)));
        root.addView(pageHost,new LinearLayout.LayoutParams(-1,0,1));
        setContentView(root);
    }

    private int dp(int n){return (int)(n*getResources().getDisplayMetrics().density+0.5f);}
    private void addButton(LinearLayout row,String text,Runnable action){
        Button b=new Button(this); b.setText(text); b.setTextColor(Color.WHITE); b.setMinWidth(dp(40)); b.setPadding(3,0,3,0);
        GradientDrawable bg = new GradientDrawable(); bg.setColor(Color.rgb(23,35,50)); bg.setCornerRadius(dp(9)); bg.setStroke(dp(1),Color.rgb(43,60,80)); b.setBackground(bg); b.setOnClickListener(v->action.run()); row.addView(b,new LinearLayout.LayoutParams(-2,dp(44)));
    }
    private Tab current(){return active>=0 && active<tabs.size()?tabs.get(active):null;}
    private void addTab(String url){
        WebView web=new WebView(this);
        WebSettings settings = web.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setSupportMultipleWindows(false);
        settings.setJavaScriptCanOpenWindowsAutomatically(false);
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        settings.setAllowFileAccessFromFileURLs(false);
        settings.setAllowUniversalAccessFromFileURLs(false);
        settings.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        settings.setGeolocationEnabled(false);
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            settings.setSafeBrowsingEnabled(true);
        }
        web.setWebChromeClient(new WebChromeClient() {
            @Override public void onPermissionRequest(PermissionRequest request) {
                request.deny();
            }
            @Override public boolean onCreateWindow(WebView view, boolean dialog, boolean userGesture, android.os.Message resultMsg) {
                return false;
            }
        });
        web.setWebViewClient(new WebViewClient(){
            @Override public boolean shouldOverrideUrlLoading(WebView v,WebResourceRequest req){return !("http".equals(req.getUrl().getScheme())||"https".equals(req.getUrl().getScheme()));}
            @Override public void onPageFinished(WebView v,String u){int i=indexOf(v); if(i>=0){tabs.get(i).url=u; String t=v.getTitle(); if(t!=null)tabs.get(i).title=t; if(i==active)address.setText(u); renderTabs(); saveHistory(t,u);}}
        });
        web.setDownloadListener((downloadUrl,ua,cd,mime,len)->{
            try { DownloadManager.Request req=new DownloadManager.Request(Uri.parse(downloadUrl)); req.setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED); String name=URLUtil.guessFileName(downloadUrl,cd,mime); req.setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS,name); ((DownloadManager)getSystemService(DOWNLOAD_SERVICE)).enqueue(req); Toast.makeText(this,"Download started",Toast.LENGTH_SHORT).show(); } catch(Exception e){Toast.makeText(this,"Download failed",Toast.LENGTH_SHORT).show();}
        });
        Tab tab=new Tab(web); tabs.add(tab); active=tabs.size()-1;
        pageHost.addView(web,new FrameLayout.LayoutParams(-1,-1)); showActive(); renderTabs();
        web.loadUrl(normalize(url));
    }
    private int indexOf(WebView v){for(int i=0;i<tabs.size();i++)if(tabs.get(i).view==v)return i;return -1;}
    private void showActive(){for(int i=0;i<tabs.size();i++)tabs.get(i).view.setVisibility(i==active?View.VISIBLE:View.GONE); if(current()!=null)address.setText(current().url);}
    private void renderTabs(){
        tabBar.removeAllViews();
        for(int i=0;i<tabs.size();i++){ final int at=i; Button b=new Button(this); String t=tabs.get(i).title; b.setText((i==active?"● ":"")+t.substring(0,Math.min(9,t.length()))+" ×"); b.setTextSize(11); b.setTextColor(Color.WHITE); b.setPadding(4,0,4,0); GradientDrawable tabBg = new GradientDrawable(); tabBg.setColor(i==active?Color.rgb(31,51,68):Color.rgb(20,32,47)); tabBg.setCornerRadius(dp(8)); tabBg.setStroke(dp(1),i==active?Color.rgb(64,99,117):Color.TRANSPARENT); b.setBackground(tabBg); b.setOnClickListener(v->{if(at<tabs.size()){active=at;showActive();renderTabs();}}); b.setOnLongClickListener(v->{closeTab(at);return true;}); tabBar.addView(b,new LinearLayout.LayoutParams(0,dp(38),1));}
        Button plus=new Button(this); plus.setText("+"); plus.setTextColor(Color.rgb(165,240,223)); plus.setBackgroundColor(Color.TRANSPARENT); plus.setOnClickListener(v->addTab(prefs.getString("home","https://example.com/"))); tabBar.addView(plus,new LinearLayout.LayoutParams(dp(42),dp(38)));
    }
    private void closeTab(int i){if(tabs.size()==1){current().view.loadUrl("https://example.com/");return;} WebView w=tabs.remove(i).view; pageHost.removeView(w);w.destroy(); if(active>=tabs.size())active=tabs.size()-1; else if(i<active)active--;showActive();renderTabs();}
    private String normalize(String s){
        s=s.trim(); if(s.isEmpty())return "https://example.com/";
        if(s.matches("(?i)^https?://.*"))return s;
        if(s.contains(" ")||!s.contains("."))try{return "https://example.com/?q="+URLEncoder.encode(s,"UTF-8");}catch(Exception ignored){}
        return "https://"+s;
    }
    private void loadAddress(String s){String u=normalize(s);if(u.isEmpty()){Toast.makeText(this,"RUSSER Search is not indexed yet. External search providers are disabled.",Toast.LENGTH_LONG).show();return;}if(current()!=null)current().view.loadUrl(u);}
    private void bookmark(){if(current()==null)return; Set<String> all=new HashSet<>(prefs.getStringSet("bookmarks",new HashSet<>()));all.add(current().url);prefs.edit().putStringSet("bookmarks",all).apply();Toast.makeText(this,"Bookmark saved",Toast.LENGTH_SHORT).show();}
    private void saveHistory(String title,String url){Set<String> h=new LinkedHashSet<>(prefs.getStringSet("history",new LinkedHashSet<>()));h.remove(url);h.add(url);while(h.size()>300)h.remove(h.iterator().next());prefs.edit().putStringSet("history",h).apply();}
    private void menu(){
        String[] items={"New tab","Bookmarks","History","Set current page as homepage","Open downloads"};
        new AlertDialog.Builder(this).setTitle("RUSSER").setItems(items,(d,n)->{
            if(n==0)addTab(prefs.getString("home","https://example.com/"));
            if(n==1||n==2){Set<String> s=prefs.getStringSet(n==1?"bookmarks":"history",new HashSet<>());String[] a=s.toArray(new String[0]);new AlertDialog.Builder(this).setTitle(items[n]).setItems(a,(x,k)->addTab(a[k])).setNegativeButton("Close",null).show();}
            if(n==3&&current()!=null){prefs.edit().putString("home",current().url).apply();Toast.makeText(this,"Homepage saved",Toast.LENGTH_SHORT).show();}
            if(n==4){Intent i=new Intent(DownloadManager.ACTION_VIEW_DOWNLOADS);try{startActivity(i);}catch(Exception ignored){}}
        }).setNegativeButton("Close",null).show();
    }
    @Override public void onBackPressed(){if(current()!=null&&current().view.canGoBack())current().view.goBack();else super.onBackPressed();}
    @Override protected void onDestroy(){for(Tab t:tabs)t.view.destroy();super.onDestroy();}
}
