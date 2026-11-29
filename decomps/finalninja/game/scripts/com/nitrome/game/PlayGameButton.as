package com.nitrome.game
{
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1797")]
   public class PlayGameButton extends SimpleButton
   {
      
      public function PlayGameButton()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         Score.value = 0;
         if(NitromeGame.selected_level == 1)
         {
            NitromeGame.timeline.tt.doTween("story");
         }
         else
         {
            NitromeGame.timeline.tt.doTween("game");
         }
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

