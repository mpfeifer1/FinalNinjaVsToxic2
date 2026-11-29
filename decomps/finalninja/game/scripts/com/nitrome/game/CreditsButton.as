package com.nitrome.game
{
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1785")]
   public class CreditsButton extends SimpleButton
   {
      
      public function CreditsButton()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         NitromeGame.transition.doTween("credits");
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

