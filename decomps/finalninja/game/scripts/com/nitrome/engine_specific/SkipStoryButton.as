package com.nitrome.engine_specific
{
   import com.nitrome.game.Key;
   import com.nitrome.util.clips.stopClips;
   import flash.display.MovieClip;
   import flash.display.Sprite;
   import flash.events.Event;
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol111")]
   public class SkipStoryButton extends Sprite
   {
      
      internal var active:Boolean = true;
      
      public function SkipStoryButton()
      {
         super();
         addEventListener(Event.ENTER_FRAME,this.onEnterFrame,false,0,true);
         addEventListener(MouseEvent.CLICK,this.onClick,false,0,true);
      }
      
      public function onClick(param1:MouseEvent) : void
      {
         if(this.active)
         {
            this.clearListeners();
            NitromeGame.transition.doTween("game");
         }
      }
      
      public function onEnterFrame(param1:Event) : void
      {
         if(Key.key_pressed && this.active)
         {
            this.clearListeners();
            NitromeGame.transition.doTween("game");
         }
      }
      
      public function clearListeners() : void
      {
         stopClips(parent as MovieClip);
         this.active = false;
         removeEventListener(Event.ENTER_FRAME,this.onEnterFrame);
         removeEventListener(MouseEvent.CLICK,this.onClick);
      }
   }
}

