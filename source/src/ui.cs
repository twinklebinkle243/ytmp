using System;
using System.IO;
using System.IO.Compression;
using System.Diagnostics;
using System.Reflection;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Media.Imaging;
using System.Windows.Markup;
using System.Text;
class Ytmp {
 static Assembly asm=Assembly.GetExecutingAssembly();
 Window win; bool mp3=true,running=false;string file;
 T C<T>(string n) where T:class{return win.FindName(n) as T;}
 Button B(string n){return C<Button>(n);}
 void Text(string n,string s){C<TextBlock>(n).Text=s;}
 void Visible(string n,bool on){C<UIElement>(n).Visibility=on?Visibility.Visible:Visibility.Collapsed;}
 static Stream Asset(string n){return asm.GetManifestResourceStream(n);}
 [STAThread] static void Main(){new Ytmp().Run();}
 [System.Runtime.InteropServices.DllImport("dwmapi.dll")]
 static extern int DwmSetWindowAttribute(IntPtr hwnd,int attr,ref int value,int size);
 void LinkDisplay(){var box=C<TextBox>("Url");bool editing=box.IsKeyboardFocused;box.Opacity=editing?1:0;Visible("ShortUrl",!editing);}
 void Run(){
 using(var stream=Asset("ui.xaml")) win=(Window)XamlReader.Load(stream);
 var icon=BitmapFrame.Create(Asset("logo.ico"));win.Icon=icon;C<Image>("Logo").Source=icon;
 C<Image>("CaptionLogo").Source=icon;
 var chrome=new System.Windows.Shell.WindowChrome{CaptionHeight=32,ResizeBorderThickness=new Thickness(5),GlassFrameThickness=new Thickness(0),CornerRadius=new CornerRadius(12),UseAeroCaptionButtons=false};
 System.Windows.Shell.WindowChrome.SetWindowChrome(win,chrome);
 foreach(var id in new[]{"Minimize","Maximize","CloseWindow"})System.Windows.Shell.WindowChrome.SetIsHitTestVisibleInChrome(B(id),true);
 win.StateChanged+=(s,e)=>B("Maximize").Content=win.WindowState==WindowState.Maximized?"\uE923":"\uE922"; B("Reveal").Click+=(s,e)=>{if(File.Exists(file))Process.Start("explorer.exe","/select,\""+file+"\"");};
 B("Minimize").Click+=(s,e)=>win.WindowState=WindowState.Minimized;
 B("Maximize").Click+=(s,e)=>win.WindowState=win.WindowState==WindowState.Maximized?WindowState.Normal:WindowState.Maximized;
 B("CloseWindow").Click+=(s,e)=>win.Close(); var url=C<TextBox>("Url");url.GotKeyboardFocus+=(s,e)=>LinkDisplay();url.LostKeyboardFocus+=(s,e)=>LinkDisplay();LinkDisplay();
 url.TextChanged+=(s,e)=>{revision++;Visible("Notice",false);if(!running){Visible("Card",false);Visible("Thumb",false);}Refresh();};
 url.KeyDown+=async(s,e)=>{if(e.Key==System.Windows.Input.Key.Enter){e.Handled=true;await Activate();}};
 B("Mp3").Click+=(s,e)=>Choose(true);B("Mp4").Click+=(s,e)=>Choose(false);
 B("Convert").Click+=async(s,e)=>await Activate();
 B("Primary").Click+=(s,e)=>{if(file!=null)Process.Start("explorer.exe","/select,\""+file+"\"");};
 Refresh(); win.Closing+=(s,e)=>{if(running){e.Cancel=true;MessageBox.Show(win,"Your download is still running.","ytmp");}};
 new Application().Run(win);
 }
 void Choose(bool audio){mp3=audio;var move=(TranslateTransform)C<Border>("Pill").RenderTransform;move.BeginAnimation(TranslateTransform.XProperty,new DoubleAnimation(audio?0:74,TimeSpan.FromMilliseconds(190)){EasingFunction=new CubicEase{EasingMode=EasingMode.EaseOut}});}
 int revision;
 void Refresh(){
 var empty=string.IsNullOrWhiteSpace(C<TextBox>("Url").Text);
 Visible("Hint",empty);B("Convert").Content=empty?"Paste":"Convert";B("Convert").IsEnabled=empty||!running;
 }
 void Notice(string message){Text("Notice",message);Visible("Notice",true);}
 static bool Parse(string text,out Uri uri){
 text=text.Trim();if(!text.Contains("://"))text="https://"+text;
 return Uri.TryCreate(text,UriKind.Absolute,out uri)&&(uri.Scheme=="http"||uri.Scheme=="https")&&uri.Host.Contains(".")&&text.IndexOfAny(new[]{' ','\r','\n','\t'})<0;
 }
 async Task Activate(){
 var box=C<TextBox>("Url");Uri uri;
 if(string.IsNullOrWhiteSpace(box.Text)){
 try{if(!Clipboard.ContainsText()){Notice("The clipboard contains no text. Copy a video link first.");return;}
 var value=Clipboard.GetText().Trim();if(!Parse(value,out uri)){Notice("The clipboard text is not a valid video link.");return;}
 box.Text=value;box.CaretIndex=value.Length;B("Convert").Focus();}
 catch(System.Runtime.InteropServices.ExternalException){Notice("Windows could not read the clipboard. Try Paste again.");}return;}
 if(running)return;if(!Parse(box.Text,out uri)){Notice("Enter a complete video or music URL.");return;}
 Visible("Notice",false);await Download(uri,mp3,revision);
 }
 void Card(string title,string detail,string action){var c=C<Border>("Card");Visible("Card",true);c.BeginAnimation(UIElement.OpacityProperty,new DoubleAnimation(.25,1,TimeSpan.FromMilliseconds(200)));Text("Title",title);Text("Detail",detail);Visible("Actions",action!=null);B("Primary").Content=action;}
 void Preview(Uri uri){
 try{var img=C<Image>("Thumb");var bitmap=new BitmapImage();bitmap.DownloadFailed+=(s,e)=>{if(img.Source==bitmap)Visible("Thumb",false);};bitmap.BeginInit();bitmap.UriSource=uri;bitmap.DecodePixelWidth=240;bitmap.EndInit();img.Source=bitmap;Visible("Thumb",true);}catch{Visible("Thumb",false);}
 }
 void EarlyPreview(Uri link){
 string id=null;var host=link.Host.ToLowerInvariant();
 if(host=="youtu.be")id=link.AbsolutePath.Trim('/');
 else if(host=="youtube.com"||host.EndsWith(".youtube.com")){id=System.Web.HttpUtility.ParseQueryString(link.Query)["v"];if(id==null){var p=link.AbsolutePath.Trim('/').Split('/');if(p.Length==2&&(p[0]=="shorts"||p[0]=="live"||p[0]=="embed"))id=p[1];}}
 if(id!=null&&System.Text.RegularExpressions.Regex.IsMatch(id,"^[A-Za-z0-9_-]{11}$"))Preview(new Uri("https://i.ytimg.com/vi/"+id+"/mqdefault.jpg"));
 } static string Tools(){
 var root=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"ytmp");Directory.CreateDirectory(root);
 var dest=Path.Combine(root,asm.ManifestModule.ModuleVersionId.ToString("N"));
 if(Directory.Exists(dest))return dest;
 var temp=dest+"-"+Guid.NewGuid().ToString("N");Directory.CreateDirectory(temp);
 try{using(var zip=new ZipArchive(Asset("tools.zip"),ZipArchiveMode.Read)){foreach(var entry in zip.Entries){if(entry.Name=="")continue;entry.ExtractToFile(Path.Combine(temp,entry.Name));}}
 using(var src=Asset("worker.exe"))using(var output=File.Create(Path.Combine(temp,"worker.exe")))src.CopyTo(output);
 try{Directory.Move(temp,dest);}catch(IOException){if(!Directory.Exists(dest))throw;}return dest;
 }finally{if(Directory.Exists(temp))Directory.Delete(temp,true);}
 }
 System.Windows.Threading.DispatcherTimer toastTimer=new System.Windows.Threading.DispatcherTimer();
 void MoveForm(bool up){
 var move=(TranslateTransform)C<StackPanel>("Form").RenderTransform;
 move.BeginAnimation(TranslateTransform.YProperty,new DoubleAnimation(up?-64:0,TimeSpan.FromMilliseconds(360)){EasingFunction=new CubicEase{EasingMode=EasingMode.EaseInOut}});
 }
 void DismissToast(object sender,EventArgs e){
     toastTimer.Stop();
     var toast=C<Border>("Toast");
     var fade=new DoubleAnimation(1,0,TimeSpan.FromMilliseconds(300)){
         EasingFunction=new QuadraticEase{EasingMode=EasingMode.EaseInOut}
     };
     fade.Completed+=(s,args)=>{if(toast.Opacity<0.001)toast.Visibility=Visibility.Collapsed;};
     toast.BeginAnimation(UIElement.OpacityProperty,fade);
 }
 void Completed(){Visible("Card",false);Visible("Toast",true);C<Border>("Toast").BeginAnimation(UIElement.OpacityProperty,new DoubleAnimation(0,1,TimeSpan.FromMilliseconds(240)));toastTimer.Interval=TimeSpan.FromSeconds(3);toastTimer.Tick-=DismissToast;toastTimer.Tick+=DismissToast;toastTimer.Start();}
 async Task Download(Uri source,bool audio,int submittedRevision){
 running=true;toastTimer.Stop();Visible("Toast",false);MoveForm(true);Refresh();Visible("Thumb",false);EarlyPreview(source);Card("Preparing download","Preparing media tools…",null);Visible("Progress",true);var progress=C<ProgressBar>("Progress");progress.IsIndeterminate=true;
 try{var tools=await Task.Run(()=>Tools());Text("Detail","Checking media…");file=null;
 var info=new ProcessStartInfo(Path.Combine(tools,"worker.exe"),"\""+tools+"\" "+(audio?"mp3":"mp4")){UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardError=true,RedirectStandardOutput=true,StandardOutputEncoding=Encoding.UTF8,StandardErrorEncoding=Encoding.UTF8};
 using(var p=Process.Start(info)){var errors=p.StandardError.ReadToEndAsync();var bytes=Encoding.UTF8.GetBytes(source.AbsoluteUri+"\n");p.StandardInput.BaseStream.Write(bytes,0,bytes.Length);p.StandardInput.Close();
 string line;while((line=await p.StandardOutput.ReadLineAsync())!=null){
 if(line.StartsWith("FILE "))file=line.Substring(5);
 if(line.StartsWith("TITLE "))Text("Title",line.Substring(6));
 if(line.StartsWith("IMAGE ")){Uri image;if(Uri.TryCreate(line.Substring(6),UriKind.Absolute,out image)&&(image.Scheme=="https"||image.Scheme=="http"))Preview(image);} if(line.StartsWith("PROGRESS ")){var value=line.Substring(9).Trim();Text("Detail",value.StartsWith("100")?"Finishing file…":"Downloading  "+value);double percent;if(double.TryParse(value.Split('%')[0],System.Globalization.NumberStyles.Float,System.Globalization.CultureInfo.InvariantCulture,out percent)){progress.IsIndeterminate=false;progress.BeginAnimation(ProgressBar.ValueProperty,new DoubleAnimation(percent,TimeSpan.FromMilliseconds(220)));}}}
 await Task.Run(()=>p.WaitForExit());string error=await errors;if(p.ExitCode!=0||!File.Exists(file))throw new Exception(string.IsNullOrWhiteSpace(error)?"No output file was produced.":error.Trim());}
 if(revision==submittedRevision)C<TextBox>("Url").Clear();Completed();
 }catch(Exception e){Card("Download failed",e.Message,null);}finally{running=false;MoveForm(false);Refresh();Visible("Progress",false);}
 }
}





