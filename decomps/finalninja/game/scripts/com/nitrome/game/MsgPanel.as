package com.nitrome.game
{
   import flash.display.MovieClip;
   import flash.events.Event;
   import flash.text.TextField;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol276")]
   public class MsgPanel extends MovieClip
   {
      
      public static const VISIBLE:int = 1;
      
      public static const FADE_IN:int = 2;
      
      public static const FADE_OUT:int = 4;
      
      public static const HIDDEN:int = 8;
      
      public static const VISIBLE_DELAY:int = 50;
      
      public static const FADE_DELAY:int = 25;
      
      public var state:int;
      
      public var msg:TextField;
      
      public var step:Number;
      
      public var count:int;
      
      public function MsgPanel()
      {
         super();
         visible = false;
         alpha = 0;
         this.state = HIDDEN;
         this.count = 0;
         this.step = 1 / FADE_DELAY;
      }
      
      public function onEnterFrame(param1:Event) : void
      {
         if(this.state == FADE_IN)
         {
            alpha += this.step;
            if(alpha >= 1)
            {
               this.state = VISIBLE;
            }
         }
         else if(this.state == VISIBLE)
         {
            ++this.count;
            if(this.count >= VISIBLE_DELAY)
            {
               this.state = FADE_OUT;
            }
         }
         else if(this.state == FADE_OUT)
         {
            alpha -= this.step;
            if(alpha <= 0)
            {
               this.state = HIDDEN;
               removeEventListener(Event.ENTER_FRAME,this.onEnterFrame);
               visible = false;
            }
         }
      }
      
      public function setMsg(param1:String) : void
      {
         this.msg.text = param1;
         this.state = FADE_IN;
         addEventListener(Event.ENTER_FRAME,this.onEnterFrame,false,0,true);
         this.count = 0;
         visible = true;
      }
   }
}

