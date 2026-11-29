package com.nitrome.util
{
   import flash.display.MovieClip;
   import flash.display.Sprite;
   import flash.display.Stage;
   import flash.events.Event;
   import flash.net.URLRequest;
   import flash.net.navigateToURL;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol2012")]
   public class Lock extends Sprite
   {
      
      private static var locked:Boolean = false;
      
      public var lock_background:MovieClip;
      
      public var lock_message:MovieClip;
      
      public function Lock()
      {
         super();
         addEventListener(Event.ADDED_TO_STAGE,this.init,false,0,true);
      }
      
      public static function urlLock(param1:Stage) : void
      {
         var _loc2_:String = null;
         if(NitromeGame.isAtURL(NitromeGame.NITROME_URL) != true)
         {
            if(!locked)
            {
               param1.addChild(new Lock());
               locked = true;
               _loc2_ = "http://www.nitrome.com/games/" + NitromeGame.game_id;
               navigateToURL(new URLRequest(_loc2_),"_blank");
            }
         }
      }
      
      private function init(param1:Event) : void
      {
         this.lock_background.width = Math.max(550,stage.stageWidth);
         this.lock_background.height = Math.max(400,stage.stageHeight);
         this.lock_message.x = stage.stageWidth * 0.5;
         this.lock_message.y = stage.stageHeight * 0.5;
         removeEventListener(Event.ADDED_TO_STAGE,this.init);
      }
   }
}

