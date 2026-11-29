package com.nitrome.game
{
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1790")]
   public class HelpButton extends SimpleButton
   {
      
      public function HelpButton()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         NitromeGame.transition.doTween("help");
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

