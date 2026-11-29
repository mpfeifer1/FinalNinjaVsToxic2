package com.nitrome.game
{
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1775")]
   public class PlayButton extends SimpleButton
   {
      
      public function PlayButton()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         NitromeGame.transition.doTween("choose_level");
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

