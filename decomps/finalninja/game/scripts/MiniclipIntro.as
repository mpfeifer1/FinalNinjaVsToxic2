package
{
   import flash.display.MovieClip;
   import flash.events.Event;
   import flash.events.MouseEvent;
   import flash.net.URLRequest;
   import flash.net.navigateToURL;
   import flash.utils.getQualifiedClassName;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol78")]
   public class MiniclipIntro extends MovieClip
   {
      
      public var mcBackground:MovieClip;
      
      public var mcAnimation:MovieClip;
      
      public function MiniclipIntro()
      {
         var _loc1_:Boolean = false;
         super();
         addFrameScript(10,frame11);
         _loc1_ = Boolean(parent) && getQualifiedClassName(parent) == "fl.livepreview::LivePreviewParent";
         if(_loc1_)
         {
            gotoAndStop("livePreview");
         }
         else
         {
            gotoAndStop("activeContent");
         }
      }
      
      public function finished() : void
      {
         var _loc1_:Event = null;
         _loc1_ = new Event(Event.COMPLETE);
         dispatchEvent(_loc1_);
      }
      
      public function clickedMiniclipLink(param1:MouseEvent) : void
      {
         navigateToURL(new URLRequest("http://www.miniclip.com/"),"_blank");
      }
      
      internal function frame11() : *
      {
         mcAnimation.x = stage.stageWidth / 2 - x;
         mcAnimation.y = stage.stageHeight / 2 - y;
         mcBackground.scaleX = stage.stageWidth / 550;
         mcBackground.scaleY = stage.stageHeight / 400;
         mcBackground.x = -x;
         mcBackground.y = -y;
         mcAnimation.mouseEnabled = false;
         mcBackground.miniclipLink.addEventListener(MouseEvent.CLICK,clickedMiniclipLink);
      }
   }
}

