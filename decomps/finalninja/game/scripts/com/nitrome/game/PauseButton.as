package com.nitrome.game
{
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1903")]
   public class PauseButton extends SimpleButton
   {
      
      public function PauseButton()
      {
         super();
         addFrameScript(0,this.frame1,9,this.frame10);
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         NitromeGame.timeline.game.pauseGame();
      }
      
      internal function frame10() : *
      {
         stop();
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

