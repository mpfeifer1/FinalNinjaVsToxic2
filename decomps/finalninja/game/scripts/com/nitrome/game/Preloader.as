package com.nitrome.game
{
   import flash.display.MovieClip;
   import flash.events.Event;
   import flash.text.TextField;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol52")]
   public class Preloader extends MovieClip
   {
      
      private var percent:uint = 0;
      
      private var load_text:TextField;
      
      public var loadedTF:TextField;
      
      private var frame:uint = 1;
      
      public function Preloader()
      {
         super();
         this.percent = 0;
         this.load_text = this.loadedTF;
         addEventListener(Event.ENTER_FRAME,this.onEnterFrame);
      }
      
      public function onEnterFrame(param1:Event) : void
      {
         var _loc2_:TextField = null;
         if(stage.loaderInfo.bytesLoaded < stage.loaderInfo.bytesTotal)
         {
            _loc2_ = this.loadedTF;
            _loc2_.text = "loading... " + int(100 * stage.loaderInfo.bytesLoaded / stage.loaderInfo.bytesTotal) + "%";
         }
         else
         {
            removeEventListener(Event.ENTER_FRAME,this.onEnterFrame);
            (parent as MovieClip).gotoAndStop("pre_nitrome");
         }
      }
   }
}

